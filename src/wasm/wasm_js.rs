// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-js.cc, src/wasm/wasm-js.h

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::include::v8_array_buffer::ArrayBufferBase;
use crate::include::v8_callbacks::wasm_async_success;
use crate::include::v8_container::Array;
use crate::include::v8_context::Context;
use crate::include::v8_data::{Data, FixedArray};
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::{FunctionCallbackInfo, ReturnValue};
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_object::{None_, SideEffectType, side_effect_type};
use crate::include::v8_persistent_handle::{Global, PersistentBase};
use crate::include::v8_promise::{Promise, Promise_Resolver};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_template::{FunctionTemplate, ObjectTemplate, Template, constructor_behavior};
use crate::include::v8_value::Value;
use crate::include::v8_wasm::{
    CompiledWasmModule, WasmModuleCompilation, WasmModuleObject_CompileOptions,
    WasmModuleObject_CompileOptions_Builtins, WasmStreaming, WasmStreaming_ModuleCachingInterface,
};
use crate::lib::__atomic::memory_order::memory_order_seq_cst;
use crate::lib::__functional::function::{__Cr_function_703b7, __Cr_function_fn_7a52a, __policy_storage};
use crate::lib::__math::traits::isfinite_f64;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_Impl_92705, unique_ptr_InstantiationResultResolver, unique_ptr_WasmStreaming,
    unique_ptr_WasmStreamingImpl,
};
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::pair::{__Cr_get_T_610_8d36b, __Cr_get_T_610_df36d, pair};
use crate::lib::__vector::vector::vector_ValueType;
use crate::lib::string::string;
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::tuple_Isolate_ptr_b82d;
use crate::lib::variant::variant_5f3a;
use crate::opaque::{ResizableFlagTag, SharedFlagTag};
use crate::src::api::api::Utils;
use crate::src::api::api_arguments::FunctionCallbackArguments;
use crate::src::api::api_natives::ApiNatives;
use crate::src::base::atomicops::Relaxed_Memcpy;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::macros::base_bit_cast_T_144_2b5b3;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::thread_id::ThreadId;
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::vector::{base_VectorOf_T_usize_249_128b5, base_Vector_d161b};
use crate::src::builtins::builtins::{Builtin, CppBuiltin};
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::codegen::signature::Signature;
use crate::src::common::globals::{
    AllocationHint, allocation_type, kDontAdapt, kMaxUInt32, kMaxUInt64, language_mode, new_js_object_type,
};
use crate::src::copies::base::logging::CmpEQImpl_ThreadId_ref_ThreadId_ref;
use crate::src::copies::lib::__memory::shared_ptr::{
    make_shared_7b50, make_shared_Resolver_0, make_shared_WasmStreaming_fe6d, make_shared_c6fe,
};
use crate::src::copies::lib::__memory::unique_ptr::{
    make_unique_0679, make_unique_Impl_3691, make_unique_InstantiateBytesResultResolver_0,
    make_unique_WasmStreaming_8004, make_unique_d337,
};
use crate::src::copies::lib::tuple::{get_0_Isolate_ptr_f68e, get_1_Isolate_ptr_48a1, get_2_Isolate_ptr_b21c};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::{ErrorUtils, FrameSkipMode, SKIP_FIRST, SKIP_UNTIL_SEEN};
use crate::src::flags::flags::{FlagValues, v8_flags};
use crate::src::handles::handles::{
    DirectHandle, DirectHandle_JSPrototype, DirectHandle_Number, Handle, HandleScope, direct_handle_Smi,
    internal_direct_handle_T_Isolate_ptr_140_6c2a3,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeDirectHandle_Union_ByteArray_FixedArray, MaybeHandle};
use crate::src::heap::factory::{Factory, Factory_JSFunctionBuilder};
use crate::src::heap::factory_base::FactoryBase;
use crate::src::init::bootstrapper::InstallError;
use crate::src::logging::counters::{Counters, Histogram};
use crate::src::numbers::conversions::{DoubleToFloat32, NumberToInt32};
use crate::src::objects::backing_store::{BackingStore, grow_mode};
use crate::src::objects::bigint::BigInt;
use crate::src::objects::casting::{
    TryCast_JSArrayBuffer_Object_Tagged, TryCast_JSReceiver_Object_DirectHandle, TryCast_JSReceiver_Object_Handle,
    TryCast_JSTypedArray_Object_Tagged, TryCast_WasmModuleObject_a2bf, internal_Cast_T_SourceLocation_520_bf315,
    internal_Cast_T_SourceLocation_520_cef79, internal_Cast_T_SourceLocation_520_d1ea1,
    internal_Cast_T_SourceLocation_520_d4b93, internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15,
    internal_Cast_Tagged_Object_SourceLocation_520_19179, internal_Cast_Tagged_Object_SourceLocation_520_4a3b5,
};
use crate::src::objects::contexts::{Context_Field, NativeContext};
use crate::src::objects::elements_kind::TERMINAL_FAST_ELEMENTS_KIND;
use crate::src::objects::fixed_array::{TaggedArrayBase_FixedArray_Object, kDefaultMode};
use crate::src::objects::function_kind::function_kind;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{
    HeapObject, IsJSFunction, IsJSObject, IsJSReceiver, IsString, IsWasmExceptionPackage, IsWasmGlobalObject,
    IsWasmInstanceObject, IsWasmMemoryObject, IsWasmModuleObject, IsWasmTableObject, IsWasmTagObject,
};
use crate::src::objects::instance_type::InstanceType;
use crate::src::objects::js_array_buffer::{JSArrayBuffer, JSTypedArray};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSGlobalObject, JSObject, JSReceiver};
use crate::src::objects::lookup::LookupIterator;
use crate::src::objects::managed::{CppGCManaged, CppGCManaged_Ptr, TypeIdForManaged};
use crate::src::objects::map::Map;
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::object_predicates::IsSmi_Tagged_Object;
use crate::src::objects::objects::{IsCallable, Object, UPDATE_WRITE_BARRIER};
use crate::src::objects::oddball::{Null, Undefined};
use crate::src::objects::oddball_predicates::{IsNullOrUndefined, IsUndefined, IsUndefined_Tagged_HeapObject};
use crate::src::objects::property::Descriptor;
use crate::src::objects::property_details::{DONT_ENUM, NONE, PropertyAttributes, READ_ONLY, Representation};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, String_};
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object, internal_Tagged_c3d49};
use crate::src::objects::templates::FunctionTemplateInfo;
use crate::src::objects::union::{JSAny, internal_Union_e13b5};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::runtime::runtime_wasm::ToUtf8Lossy;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::wasm::canonical_types::{GetTypeCanonicalizer, TypeCanonicalizer};
use crate::src::wasm::streaming_decoder::StreamingDecoder;
use crate::src::wasm::value_type::{
    CanonicalSig, CanonicalTypeIndex, CanonicalValueType, TypeIndex, ValueType, ValueTypeBase, generic_kind, kBottom,
    kF16, kF32, kF64, kI16, kI32, kI64, kI8, kRef, kRefNull, kS128, kTop, kVoid, kWasmAnyRef, kWasmArrayRef,
    kWasmEqRef, kWasmExnRef, kWasmExternRef, kWasmF32, kWasmF64, kWasmFuncRef, kWasmI31Ref, kWasmI32, kWasmI64,
    kWasmS128, kWasmStringRef, kWasmStructRef, kWasmVoid, ref_type_kind,
};
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_constants::kWasmPageSize;
use crate::src::wasm::wasm_engine::{
    CompilationResultResolver, CompilationResultResolver_vtable, GetWasmEngine, InstantiationResultResolver,
    WasmEngine, max_module_size, max_table_init_entries, max_table_size,
};
use crate::src::wasm::wasm_features::{CompileTimeImports, WasmEnabledFeatures, compile_time_import};
use crate::src::wasm::wasm_limits::{
    kSpecMaxMemory32Pages, kSpecMaxMemory64Pages, kV8MaxWasmFunctionParams, kV8MaxWasmMemory64Pages,
};
use crate::src::wasm::wasm_memory_map_descriptor::WasmMemoryMapDescriptor;
use crate::src::wasm::wasm_module::{
    AddressType, ErrorStringForCodegen, GetCustomSections, GetExports, GetImports, IsWasmCodegenAllowed, WasmModule,
    address_type,
};
use crate::src::wasm::wasm_objects::{
    DecodeI32ExceptionValue, DecodeI64ExceptionValue, EncodeI32ExceptionValue, EncodeI64ExceptionValue, JSToWasmObject,
    JSToWasmObject_WasmModule_ptr, NewPromisingWasmFunction, WasmDispatchTable, WasmExceptionPackage, WasmExceptionTag,
    WasmExportedFunction, WasmExportedFunctionData, WasmGlobalObject, WasmInstanceObject, WasmMemoryObject,
    WasmModuleObject, WasmNull, WasmSuspendingObject, WasmTableObject, WasmTagObject, WasmToJSObject,
    WasmTrustedInstanceData, kUnshareStrings,
};
use crate::src::wasm::wasm_result::ErrorThrower;

/// This is the implementation of the public `WasmStreaming` API, see
/// `include/v8-wasm.h`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreaming_WasmStreamingImpl {
    pub i_isolate_: *mut Isolate,
    pub streaming_decoder_: shared_ptr<StreamingDecoder, *mut StreamingDecoder>,
    pub resolver_: shared_ptr<CompilationResultResolver, *mut CompilationResultResolver>,
}

impl WasmStreaming_WasmStreamingImpl {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        shared_ptr::<CompilationResultResolver, *mut CompilationResultResolver>::dtor(&raw mut (*this).resolver_);
        shared_ptr::<StreamingDecoder, *mut StreamingDecoder>::dtor(&raw mut (*this).streaming_decoder_);
    }

    #[inline]
    pub unsafe fn new(
        isolate: *mut Isolate,
        api_method_name: *const i8,
        compile_imports: *mut CompileTimeImports,
        mut resolver: shared_ptr<CompilationResultResolver, *mut CompilationResultResolver>,
    ) -> Self {
        let _resolver = rt::guard(&raw mut resolver);
        let mut this = Self {
            i_isolate_: isolate,
            streaming_decoder_: rt::room!(shared_ptr<StreamingDecoder, *mut StreamingDecoder>),
            resolver_: rt::room!(shared_ptr<CompilationResultResolver, *mut CompilationResultResolver>),
        };
        this.streaming_decoder_ = {
            rt::temp!(t_1, CompileTimeImports);
            WasmEngine::StartStreamingCompilation(
                GetWasmEngine(),
                WasmEnabledFeatures::FromIsolate(this.i_isolate_),
                {
                    CompileTimeImports::wasm_ctor_CompileTimeImports_ref_30145(t_1.p(), compile_imports);
                    t_1.live()
                },
                api_method_name,
                shared_ptr::<CompilationResultResolver, *mut CompilationResultResolver>::__Cr_new_T_d58d3(resolver),
            )
        };
        this.resolver_ = shared_ptr::<CompilationResultResolver, *mut CompilationResultResolver>::__Cr_new_T_8c1f9(
            &raw mut resolver,
        );
        StreamingDecoder::InitializeIsolateSpecificInfo(this.streaming_decoder_.op_arrow(), isolate);
        this
    }

    #[inline]
    pub unsafe fn OnBytesReceived(this: *mut Self, bytes: *const u8, size: usize) {
        StreamingDecoder::OnBytesReceived(
            (*this).streaming_decoder_.op_arrow(),
            base_VectorOf_T_usize_249_128b5::<u8>(bytes, size),
        );
    }

    #[inline]
    pub unsafe fn Finish(
        this: *mut Self,
        caching_callback: *const __Cr_function_703b7<
            *const __policy_storage,
            *mut WasmStreaming_ModuleCachingInterface,
        >,
    ) {
        // Finish can only be called on the main thread of the isolate.
        let _cmp = CmpEQImpl_ThreadId_ref_ThreadId_ref(Isolate::thread_id((*this).i_isolate_), ThreadId::Current());
        rt::check!(_cmp, V8_Fatal, c"i_isolate_->thread_id() == base::ThreadId::Current()");
        // Hold a local reference in case the embedder destroys `WasmStreaming`
        // inside `caching_callback`.
        let mut streaming_decoder =
            shared_ptr::<StreamingDecoder, *mut StreamingDecoder>::__Cr_new_T_d58d3((*this).streaming_decoder_);
        let _streaming_decoder = rt::guard(&raw mut streaming_decoder);
        StreamingDecoder::Finish(streaming_decoder.op_arrow(), caching_callback, false);
    }

    #[inline]
    pub unsafe fn Abort(this: *mut Self, exception: MaybeHandle<JSAny>) {
        let _scope = rt::scoped(HandleScope::new((*this).i_isolate_));
        StreamingDecoder::Abort((*this).streaming_decoder_.op_arrow());
        // If no exception value is provided, we do not reject the promise. This can
        // happen when streaming compilation gets aborted when no script execution
        // is allowed anymore, e.g. when a browser tab gets refreshed.
        if exception.base.is_null() {
            return;
        }
        let this_1 = (*this).resolver_.op_arrow();
        ((**(this_1 as *const *const CompilationResultResolver_vtable)).OnCompilationFailed)(
            this_1,
            rt::same_bytes(DirectHandle::<JSAny>::internal_new_T_674_f08ef(exception.ToHandleChecked())),
        );
    }

    #[inline]
    pub unsafe fn SetMoreFunctionsCanBeSerializedCallback(
        this: *mut Self,
        callback: *mut __Cr_function_703b7<*const __policy_storage, *mut CompiledWasmModule>,
    ) {
        {
            rt::temp!(t_2, WasmStreaming_WasmStreamingImpl_SetMoreFunctionsCanBeSerializedCallback_Lambda);
            rt::temp!(t_1, __Cr_function_fn_7a52a);
            StreamingDecoder::SetMoreFunctionsCanBeSerializedCallback((*this).streaming_decoder_.op_arrow(), {
                __Cr_function_fn_7a52a::__Cr_ctor_Lambda_void_Lambda_647_85f76(t_1.p(), {
                    *t_2.p() = WasmStreaming_WasmStreamingImpl_SetMoreFunctionsCanBeSerializedCallback_Lambda { callback: __Cr_function_703b7::<*const __policy_storage, *mut CompiledWasmModule>::__Cr_new_function_fn_ref_bc0ac(callback), url: StreamingDecoder::shared_url((*this).streaming_decoder_.op_arrow()) };
                    t_2.live()
                });
                t_1.live()
            });
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreaming_WasmStreamingImpl_SetMoreFunctionsCanBeSerializedCallback_Lambda {
    pub callback: __Cr_function_703b7<*const __policy_storage, *mut CompiledWasmModule>,
    pub url: shared_ptr<string, *const string>,
}

impl rt::Destroy for WasmStreaming_WasmStreamingImpl_SetMoreFunctionsCanBeSerializedCallback_Lambda {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmStreaming_WasmStreamingImpl_SetMoreFunctionsCanBeSerializedCallback_Lambda) {
        WasmStreaming_WasmStreamingImpl_SetMoreFunctionsCanBeSerializedCallback_Lambda::dtor(this)
    }
}

impl WasmStreaming_WasmStreamingImpl_SetMoreFunctionsCanBeSerializedCallback_Lambda {
    #[inline]
    pub unsafe fn v8_new_Lambda_ref_52bb0(p1: *const Self) -> Self {
        Self {
            callback:
                __Cr_function_703b7::<*const __policy_storage, *mut CompiledWasmModule>::__Cr_new_function_fn_ref_4e2e2(
                    &raw const (*p1).callback,
                ),
            url: shared_ptr::<string, *const string>::__Cr_new_T_d58d3((*p1).url),
        }
    }

    #[inline]
    pub unsafe fn v8_new_Lambda_ref_6af67(p1: *mut Self) -> Self {
        Self {
            callback:
                __Cr_function_703b7::<*const __policy_storage, *mut CompiledWasmModule>::__Cr_new_function_fn_ref_bc0ac(
                    &raw mut (*p1).callback,
                ),
            url: shared_ptr::<string, *const string>::__Cr_new_T_9d0fb(&raw mut (*p1).url),
        }
    }

    #[inline]
    pub unsafe fn call(this: *const Self, native_module: shared_ptr<NativeModule, *mut NativeModule>) {
        {
            rt::temp!(t_2, string);
            rt::temp!(t_1, CompiledWasmModule);
            CompiledWasmModule::ctor_shared_ptr_NativeModule(
                t_1.p(),
                shared_ptr::<NativeModule, *mut NativeModule>::__Cr_new_T_d58d3(native_module),
                {
                    string::__Cr_ctor_string_ref_366d5(t_2.p(), (*this).url.op_deref());
                    t_2.live()
                },
            );
            __Cr_function_703b7::<*const __policy_storage, *mut CompiledWasmModule>::__Cr_call_T_const_fdabb(
                &raw const (*this).callback,
                t_1.live(),
            );
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        shared_ptr::<string, *const string>::dtor(&raw mut (*this).url);
        __Cr_function_703b7::<*const __policy_storage, *mut CompiledWasmModule>::__Cr_dtor_fc0b2(
            &raw mut (*this).callback,
        );
    }
}

impl WasmStreaming_WasmStreamingImpl {
    #[inline]
    pub unsafe fn SetHasCompiledModuleBytes(this: *mut Self) {
        StreamingDecoder::SetHasCompiledModuleBytes((*this).streaming_decoder_.op_arrow());
    }

    #[inline]
    pub unsafe fn SetUrl(this: *mut Self, url: basic_string_view<i8, char_traits_i8>) {
        StreamingDecoder::SetUrl((*this).streaming_decoder_.op_arrow(), url);
    }
}

impl WasmStreaming {
    pub unsafe fn ctor(this: *mut Self, mut impl_: unique_ptr_WasmStreamingImpl) {
        let _impl = rt::guard(&raw mut impl_);
        (*this).impl_ = unique_ptr_WasmStreamingImpl::new(&raw mut impl_);
    }

    /// The destructor is defined here because we have a unique_ptr with forward
    /// declaration.
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_WasmStreamingImpl::__Cr_dtor_54072(&raw mut (*this).impl_); }

    /// *
    /// Pass a new chunk of bytes to WebAssembly streaming compilation.
    /// The buffer passed into {OnBytesReceived} is owned by the caller.
    pub unsafe fn OnBytesReceived(this: *mut Self, bytes: *const u8, size: usize) {
        WasmStreaming_WasmStreamingImpl::OnBytesReceived((*this).impl_.op_arrow(), bytes, size);
    }

    /// *
    /// {Finish} should be called after all received bytes where passed to
    /// {OnBytesReceived} to tell V8 that there will be no more bytes. {Finish}
    /// must not be called after {Abort} has been called already.
    /// If {SetHasCompiledModuleBytes()} was called before, a {caching_callback}
    /// can be passed which can inspect the full received wire bytes and set cached
    /// module bytes which will be deserialized then. This callback will happen
    /// synchronously within this call; the callback is not stored.
    pub unsafe fn Finish(
        this: *mut Self,
        caching_callback: *const __Cr_function_703b7<
            *const __policy_storage,
            *mut WasmStreaming_ModuleCachingInterface,
        >,
    ) {
        WasmStreaming_WasmStreamingImpl::Finish((*this).impl_.op_arrow(), caching_callback);
    }

    /// *
    /// Abort streaming compilation. If {exception} has a value, then the promise
    /// associated with streaming compilation is rejected with that value. If
    /// {exception} does not have value, the promise does not get rejected.
    /// {Abort} must not be called repeatedly, or after {Finish}.
    pub unsafe fn Abort(this: *mut Self, mut exception: MaybeLocal<Value>) {
        let mut maybe_exception = MaybeHandle::<JSAny>::new();
        if !exception.IsEmpty() {
            maybe_exception =
                MaybeHandle::<JSAny>::new_T_39::<JSAny>(internal_Cast_T_SourceLocation_520_d4b93::<Object, JSAny>(
                    Utils::OpenHandle_Data_ptr(
                        Local::<Value>::op_deref(&MaybeLocal::<Value>::ToLocalChecked(&raw mut exception))
                            as *const Data,
                        false,
                    ),
                    SourceLocation::CurrentIfDebug(),
                ));
        }
        WasmStreaming_WasmStreamingImpl::Abort((*this).impl_.op_arrow(), maybe_exception);
    }

    /// *
    /// Mark that the embedder has (potentially) cached compiled module bytes (i.e.
    /// a serialized {CompiledWasmModule}) that could match this streaming request.
    /// This will cause V8 to skip streaming compilation.
    /// The embedder should then pass a callback to the {Finish} method to pass the
    /// serialized bytes, after potentially checking their validity against the
    /// full received wire bytes.
    pub unsafe fn SetHasCompiledModuleBytes(this: *mut Self) {
        WasmStreaming_WasmStreamingImpl::SetHasCompiledModuleBytes((*this).impl_.op_arrow());
    }

    /// *
    /// Sets a callback which is called whenever a significant number of new
    /// functions are ready for serialization.
    pub unsafe fn SetMoreFunctionsCanBeSerializedCallback(
        this: *mut Self,
        callback: *mut __Cr_function_703b7<*const __policy_storage, *mut CompiledWasmModule>,
    ) {
        WasmStreaming_WasmStreamingImpl::SetMoreFunctionsCanBeSerializedCallback(
            (*this).impl_.op_arrow(),
            &mut rt::scoped(
                __Cr_function_703b7::<*const __policy_storage, *mut CompiledWasmModule>::__Cr_new_function_fn_ref_bc0ac(
                    callback,
                ),
            )
            .0,
        );
    }

    /// Sets the UTF-8 encoded source URL for the {Script} object. This must be
    /// called before {Finish}.
    pub unsafe fn SetUrl(this: *mut Self, url: *const i8, length: usize) {
        WasmStreaming_WasmStreamingImpl::SetUrl(
            (*this).impl_.op_arrow(),
            basic_string_view::<i8, char_traits_i8>::new_T(url, length),
        );
    }

    /// *
    /// Unpacks a {WasmStreaming} object wrapped in a {CppGCManaged} for the
    /// embedder. Since the embedder is on the other side of the API, it cannot
    /// unpack the {CppGCManaged} itself.
    pub unsafe fn Unpack(
        isolate: *mut crate::include::v8_isolate::Isolate,
        data: Local<Data>,
    ) -> shared_ptr<Self, *mut Self> {
        let i_isolate = isolate as *mut Isolate;
        let _scope = rt::scoped(HandleScope::new(i_isolate));
        let managed = internal_Cast_T_SourceLocation_520_cef79::<Object, CppGCManaged<Self>>(
            Utils::OpenDirectHandle_Data_ptr(Local::<Data>::op_deref(&raw const data), false),
            SourceLocation::CurrentIfDebug(),
        );
        let mut streaming = CppGCManaged::<Self>::get::<{ TypeIdForManaged::<Self>::internal_value_0d20c }>(
            managed.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        );
        let _streaming = rt::guard(&raw mut streaming);
        CppGCManaged::<Self>::SetManagedObject::<{ TypeIdForManaged::<Self>::internal_value_0d20c }>(
            managed.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            shared_ptr::<Self, *mut Self>::__Cr_new_2f63b(),
            i_isolate,
            0,
        );
        core::mem::forget(_streaming);
        streaming
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmModuleCompilation_Impl {
    pub resolver_: shared_ptr<WasmModuleCompilation_Impl_Resolver, *mut WasmModuleCompilation_Impl_Resolver>,
    pub streaming_decoder_: shared_ptr<StreamingDecoder, *mut StreamingDecoder>,
}

impl WasmModuleCompilation_Impl {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        shared_ptr::<StreamingDecoder, *mut StreamingDecoder>::dtor(&raw mut (*this).streaming_decoder_);
        shared_ptr::<WasmModuleCompilation_Impl_Resolver, *mut WasmModuleCompilation_Impl_Resolver>::dtor(
            &raw mut (*this).resolver_,
        );
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        enabled_features: WasmEnabledFeatures,
        compile_imports: *mut CompileTimeImports,
    ) {
        (*this).resolver_ = make_shared_Resolver_0();
        (*this).streaming_decoder_ = {
            rt::temp!(t_1, CompileTimeImports);
            WasmEngine::StartStreamingCompilation(
                GetWasmEngine(),
                enabled_features,
                {
                    CompileTimeImports::wasm_ctor_CompileTimeImports_ref_30145(t_1.p(), compile_imports);
                    t_1.live()
                },
                c"WasmModuleCompilation".as_ptr(),
                shared_ptr::<CompilationResultResolver, *mut CompilationResultResolver>::__Cr_new_T_407_d4e4d::<
                    WasmModuleCompilation_Impl_Resolver,
                >((*this).resolver_),
            )
        };
    }

    #[inline]
    pub unsafe fn OnBytesReceived(this: *mut Self, bytes: *const u8, size: usize) {
        StreamingDecoder::OnBytesReceived(
            (*this).streaming_decoder_.op_arrow(),
            base_VectorOf_T_usize_249_128b5::<u8>(bytes, size),
        );
    }

    #[inline]
    pub unsafe fn Finish(
        this: *mut Self,
        isolate: *mut crate::include::v8_isolate::Isolate,
        caching_callback: *const __Cr_function_703b7<
            *const __policy_storage,
            *mut WasmStreaming_ModuleCachingInterface,
        >,
        resolution_callback: *const __Cr_function_703b7<*const __policy_storage, *mut variant_5f3a>,
    ) {
        __Cr_function_703b7::<*const __policy_storage, *mut variant_5f3a>::__Cr_op_assign_function_fn_ref_0f945(
            &raw mut (*(*this).resolver_.op_arrow()).callback_,
            resolution_callback,
        );
        // Hold a local reference in case the embedder destroys
        // `WasmModuleCompilation` inside `caching_callback` or
        // `resolution_callback`.
        let mut streaming_decoder =
            shared_ptr::<StreamingDecoder, *mut StreamingDecoder>::__Cr_new_T_d58d3((*this).streaming_decoder_);
        let _streaming_decoder = rt::guard(&raw mut streaming_decoder);
        StreamingDecoder::InitializeIsolateSpecificInfo(streaming_decoder.op_arrow(), isolate as *mut Isolate);
        // `WasmModuleCompilation` invokes a C++ callback with the compiled
        // `WasmModuleObject` without resolving JS promises or instantiating the
        // module, and Node.js (`DeserializeWasmModule`) relies on synchronous
        // completion when cached module bytes are accepted.
        StreamingDecoder::Finish(
            streaming_decoder.op_arrow(),
            caching_callback,
            /* can_finish_synchronously= */ true,
        );
    }

    #[inline]
    pub unsafe fn Abort(this: *mut Self) { StreamingDecoder::Abort((*this).streaming_decoder_.op_arrow()); }

    #[inline]
    pub unsafe fn SetMoreFunctionsCanBeSerializedCallback(
        this: *mut Self,
        callback: *mut __Cr_function_703b7<*const __policy_storage, *mut CompiledWasmModule>,
    ) {
        {
            rt::temp!(t_2, WasmModuleCompilation_Impl_SetMoreFunctionsCanBeSerializedCallback_Lambda);
            rt::temp!(t_1, __Cr_function_fn_7a52a);
            StreamingDecoder::SetMoreFunctionsCanBeSerializedCallback((*this).streaming_decoder_.op_arrow(), {
                __Cr_function_fn_7a52a::__Cr_ctor_Lambda_void_Lambda_647_0c89f(t_1.p(), {
                    *t_2.p() = WasmModuleCompilation_Impl_SetMoreFunctionsCanBeSerializedCallback_Lambda { callback: __Cr_function_703b7::<*const __policy_storage, *mut CompiledWasmModule>::__Cr_new_function_fn_ref_bc0ac(callback), url: StreamingDecoder::shared_url((*this).streaming_decoder_.op_arrow()) };
                    t_2.live()
                });
                t_1.live()
            });
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmModuleCompilation_Impl_SetMoreFunctionsCanBeSerializedCallback_Lambda {
    pub callback: __Cr_function_703b7<*const __policy_storage, *mut CompiledWasmModule>,
    pub url: shared_ptr<string, *const string>,
}

impl rt::Destroy for WasmModuleCompilation_Impl_SetMoreFunctionsCanBeSerializedCallback_Lambda {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmModuleCompilation_Impl_SetMoreFunctionsCanBeSerializedCallback_Lambda) {
        WasmModuleCompilation_Impl_SetMoreFunctionsCanBeSerializedCallback_Lambda::dtor(this)
    }
}

impl WasmModuleCompilation_Impl_SetMoreFunctionsCanBeSerializedCallback_Lambda {
    #[inline]
    pub unsafe fn v8_new_Lambda_ref_c9d32(p1: *const Self) -> Self {
        Self {
            callback:
                __Cr_function_703b7::<*const __policy_storage, *mut CompiledWasmModule>::__Cr_new_function_fn_ref_4e2e2(
                    &raw const (*p1).callback,
                ),
            url: shared_ptr::<string, *const string>::__Cr_new_T_d58d3((*p1).url),
        }
    }

    #[inline]
    pub unsafe fn v8_new_Lambda_ref_3a835(p1: *mut Self) -> Self {
        Self {
            callback:
                __Cr_function_703b7::<*const __policy_storage, *mut CompiledWasmModule>::__Cr_new_function_fn_ref_bc0ac(
                    &raw mut (*p1).callback,
                ),
            url: shared_ptr::<string, *const string>::__Cr_new_T_9d0fb(&raw mut (*p1).url),
        }
    }

    #[inline]
    pub unsafe fn call(this: *const Self, native_module: shared_ptr<NativeModule, *mut NativeModule>) {
        {
            rt::temp!(t_2, string);
            rt::temp!(t_1, CompiledWasmModule);
            CompiledWasmModule::ctor_shared_ptr_NativeModule(
                t_1.p(),
                shared_ptr::<NativeModule, *mut NativeModule>::__Cr_new_T_d58d3(native_module),
                {
                    string::__Cr_ctor_string_ref_366d5(t_2.p(), (*this).url.op_deref());
                    t_2.live()
                },
            );
            __Cr_function_703b7::<*const __policy_storage, *mut CompiledWasmModule>::__Cr_call_T_const_fdabb(
                &raw const (*this).callback,
                t_1.live(),
            );
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        shared_ptr::<string, *const string>::dtor(&raw mut (*this).url);
        __Cr_function_703b7::<*const __policy_storage, *mut CompiledWasmModule>::__Cr_dtor_fc0b2(
            &raw mut (*this).callback,
        );
    }
}

impl WasmModuleCompilation_Impl {
    #[inline]
    pub unsafe fn SetHasCompiledModuleBytes(this: *mut Self) {
        StreamingDecoder::SetHasCompiledModuleBytes((*this).streaming_decoder_.op_arrow());
    }

    #[inline]
    pub unsafe fn SetUrl(this: *mut Self, url: basic_string_view<i8, char_traits_i8>) {
        StreamingDecoder::SetUrl((*this).streaming_decoder_.op_arrow(), url);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmModuleCompilation_Impl_Resolver_vtable {
    pub OnCompilationSucceeded: unsafe fn(*mut WasmModuleCompilation_Impl_Resolver, usize),
    pub OnCompilationFailed: unsafe fn(*mut WasmModuleCompilation_Impl_Resolver, usize),
    pub destroy: unsafe fn(*mut WasmModuleCompilation_Impl_Resolver),
    pub delete: unsafe fn(*mut WasmModuleCompilation_Impl_Resolver),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmModuleCompilation_Impl_Resolver {
    pub base: CompilationResultResolver,
    pub callback_: __Cr_function_703b7<*const __policy_storage, *mut variant_5f3a>,
}

pub static WasmModuleCompilation_Impl_Resolver_VTABLE: rt::Const<(
    rt::VTable<WasmModuleCompilation_Impl_Resolver_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmModuleCompilation_Impl_Resolver_vtable {
        OnCompilationSucceeded: |p0, p1| unsafe {
            WasmModuleCompilation_Impl_Resolver::OnCompilationSucceeded(p0, rt::same_bytes(p1))
        },
        OnCompilationFailed: |p0, p1| unsafe {
            WasmModuleCompilation_Impl_Resolver::OnCompilationFailed(p0, rt::same_bytes(p1))
        },
        destroy: WasmModuleCompilation_Impl_Resolver::dtor,
        delete: |p0| unsafe {
            WasmModuleCompilation_Impl_Resolver::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl WasmModuleCompilation_Impl_Resolver {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: CompilationResultResolver::new(),
            callback_: __Cr_function_703b7::<*const __policy_storage, *mut variant_5f3a>::__Cr_new_c6cf0(),
        };
        this.base.vptr = &raw const WasmModuleCompilation_Impl_Resolver_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_function_703b7::<*const __policy_storage, *mut variant_5f3a>::__Cr_dtor_63586(&raw mut (*this).callback_);
        CompilationResultResolver::dtor(this as *mut CompilationResultResolver);
    }

    #[inline]
    pub unsafe fn OnCompilationSucceeded(this: *mut Self, result: DirectHandle<WasmModuleObject>) {
        __Cr_function_703b7::<*const __policy_storage, *mut variant_5f3a>::__Cr_call_T_const_031c3(
            &raw const (*this).callback_,
            variant_5f3a::__Cr_new_T_1199_190ad(Utils::ToLocal_DirectHandle_WasmModuleObject(result)),
        );
    }

    #[inline]
    pub unsafe fn OnCompilationFailed(this: *mut Self, error_reason: DirectHandle<JSAny>) {
        __Cr_function_703b7::<*const __policy_storage, *mut variant_5f3a>::__Cr_call_T_const_031c3(
            &raw const (*this).callback_,
            variant_5f3a::__Cr_new_T_1199_7e8d7(Utils::ToLocal_DirectHandle_Object(
                DirectHandle::<Object>::new_T_669::<JSAny>(error_reason),
            )),
        );
    }
}

impl WasmModuleCompilation {
    /// *
    /// Start an asynchronous module compilation, applying the given compile
    /// options. This can be called on any thread. Providing
    /// {CompileOptions::source_url} is equivalent to calling {SetUrl}.
    /// TODO(clemensb): Add some way to pass enabled features.
    /// TODO(clemensb): Pass enabled features.
    pub unsafe fn ctor(this: *mut Self, options: *const WasmModuleObject_CompileOptions) {
        (*this).impl_ = {
            rt::temp!(t_1, CompileTimeImports);
            make_unique_Impl_3691(WasmEnabledFeatures::FromFlags(), {
                CompileTimeImportsFromOptions(t_1.p(), options);
                t_1.live()
            })
        };
        if !(*options).source_url.empty() {
            WasmModuleCompilation_Impl::SetUrl((*this).impl_.op_arrow(), (*options).source_url);
        }
    }

    pub unsafe fn dtor(this: *mut Self) { __Cr_unique_ptr_Impl_92705::__Cr_dtor_64122(&raw mut (*this).impl_); }

    /// *
    /// Pass a new chunk of bytes to WebAssembly compilation.
    /// The buffer passed into {OnBytesReceived} is owned by the caller and will
    /// not be accessed any more after this call returns.
    pub unsafe fn OnBytesReceived(this: *mut Self, bytes: *const u8, size: usize) {
        WasmModuleCompilation_Impl::OnBytesReceived((*this).impl_.op_arrow(), bytes, size);
    }

    /// *
    /// {Finish} must be called on the main thread after all bytes were passed to
    /// {OnBytesReceived}.
    /// It eventually calls the provided callback to deliver the compiled module or
    /// an error. This callback will also be called in foreground, but not
    /// necessarily within this call.
    /// {Finish} must not be called after {Abort} has been called already.
    /// If {SetHasCompiledModuleBytes()} was called before, a {caching_callback}
    /// can be passed which can inspect the full received wire bytes and set cached
    /// module bytes which will be deserialized then. This callback will happen
    /// synchronously within this call; the callback is not stored.
    pub unsafe fn Finish(
        this: *mut Self,
        isolate: *mut crate::include::v8_isolate::Isolate,
        caching_callback: *const __Cr_function_703b7<
            *const __policy_storage,
            *mut WasmStreaming_ModuleCachingInterface,
        >,
        resolution_callback: *const __Cr_function_703b7<*const __policy_storage, *mut variant_5f3a>,
    ) {
        WasmModuleCompilation_Impl::Finish((*this).impl_.op_arrow(), isolate, caching_callback, resolution_callback);
    }

    /// *
    /// Abort compilation. This can be called from any thread.
    /// {Abort} must not be called repeatedly, or after {Finish}.
    pub unsafe fn Abort(this: *mut Self) { WasmModuleCompilation_Impl::Abort((*this).impl_.op_arrow()); }

    /// *
    /// Mark that the embedder has (potentially) cached compiled module bytes (i.e.
    /// a serialized {CompiledWasmModule}) that could match this streaming request.
    /// This will cause V8 to skip streaming compilation.
    /// The embedder should then pass a callback to the {Finish} method to pass the
    /// serialized bytes, after potentially checking their validity against the
    /// full received wire bytes.
    pub unsafe fn SetHasCompiledModuleBytes(this: *mut Self) {
        WasmModuleCompilation_Impl::SetHasCompiledModuleBytes((*this).impl_.op_arrow());
    }

    /// *
    /// Sets a callback which is called whenever a significant number of new
    /// functions are ready for serialization.
    pub unsafe fn SetMoreFunctionsCanBeSerializedCallback(
        this: *mut Self,
        callback: *mut __Cr_function_703b7<*const __policy_storage, *mut CompiledWasmModule>,
    ) {
        WasmModuleCompilation_Impl::SetMoreFunctionsCanBeSerializedCallback(
            (*this).impl_.op_arrow(),
            &mut rt::scoped(
                __Cr_function_703b7::<*const __policy_storage, *mut CompiledWasmModule>::__Cr_new_function_fn_ref_bc0ac(
                    callback,
                ),
            )
            .0,
        );
    }

    /// Sets the UTF-8 encoded source URL for the {Script} object. This must be
    /// called before {Finish}.
    pub unsafe fn SetUrl(this: *mut Self, url: *const i8, length: usize) {
        WasmModuleCompilation_Impl::SetUrl(
            (*this).impl_.op_arrow(),
            basic_string_view::<i8, char_traits_i8>::new_T(url, length),
        );
    }
}

pub unsafe fn v8_str(isolate: *mut Isolate, str_: *const i8) -> DirectHandle<String_> {
    DirectHandle::<String_>::internal_new_T_674_f08ef(
        FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            str_,
            allocation_type::kYoung,
        ),
    )
}

pub unsafe fn GetArgumentAsModule(
    arg0: DirectHandle<Object>,
    thrower: *mut ErrorThrower,
) -> MaybeDirectHandle<WasmModuleObject> {
    if !IsWasmModuleObject(arg0.internal_op_deref_const_1a7e3()) {
        ErrorThrower::TypeError(thrower, c"Argument 0 must be a WebAssembly.Module".as_ptr(), rt::va!());
        return MaybeDirectHandle::<WasmModuleObject>::new();
    }
    MaybeDirectHandle::<WasmModuleObject>::new_T_259::<WasmModuleObject>(internal_Cast_T_SourceLocation_520_cef79::<
        Object,
        WasmModuleObject,
    >(arg0, SourceLocation::CurrentIfDebug()))
}

pub unsafe fn GetFirstArgumentAsModule(
    info: *const FunctionCallbackInfo<Value>,
    thrower: *mut ErrorThrower,
) -> MaybeDirectHandle<WasmModuleObject> {
    GetArgumentAsModule(
        Utils::OpenDirectHandle_Data_ptr(
            Local::<Value>::op_deref(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 0)) as *const Data,
            false,
        ),
        thrower,
    )
}

pub unsafe fn GetArgumentAsTag(
    arg0: DirectHandle<Object>,
    thrower: *mut ErrorThrower,
) -> MaybeDirectHandle<WasmTagObject> {
    if !IsWasmTagObject(arg0.internal_op_deref_const_1a7e3()) {
        ErrorThrower::TypeError(thrower, c"Argument 0 must be a WebAssembly.Tag".as_ptr(), rt::va!());
        return MaybeDirectHandle::<WasmTagObject>::new();
    }
    MaybeDirectHandle::<WasmTagObject>::new_T_259::<WasmTagObject>(internal_Cast_T_SourceLocation_520_cef79::<
        Object,
        WasmTagObject,
    >(arg0, SourceLocation::CurrentIfDebug()))
}

pub unsafe fn GetFirstArgumentAsTag(
    info: *const FunctionCallbackInfo<Value>,
    thrower: *mut ErrorThrower,
) -> MaybeDirectHandle<WasmTagObject> {
    GetArgumentAsTag(
        Utils::OpenDirectHandle_Data_ptr(
            Local::<Value>::op_deref(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 0)) as *const Data,
            false,
        ),
        thrower,
    )
}

pub unsafe fn GetAndCopyArgumentAsBytes(
    ret: *mut UniqueArray<u8, *const u8>,
    source: DirectHandle<Object>,
    max_length: usize,
    thrower: *mut ErrorThrower,
) {
    let mut buffer = internal_Tagged_c3d49::<JSArrayBuffer, Tagged_HeapObject>::new();
    let start: *const u8;
    let length: usize;
    if TryCast_JSArrayBuffer_Object_Tagged(source.internal_op_deref_const_1a7e3(), &raw mut buffer)
        && !*StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&JSArrayBuffer::is_shared(buffer.op_arrow()))
    {
        // A raw array buffer was passed.
        start = JSArrayBuffer::backing_store(buffer.op_arrow()) as *const u8;
        length = JSArrayBuffer::GetByteLength(buffer.op_arrow());
    } else {
        let mut array = internal_Tagged_c3d49::<JSTypedArray, Tagged_HeapObject>::new();
        if TryCast_JSTypedArray_Object_Tagged(source.internal_op_deref_const_1a7e3(), &raw mut array) {
            // A TypedArray was passed.
            start = JSTypedArray::DataPtr(array.op_arrow()) as *const u8;
            length = JSTypedArray::GetByteLength(array.op_arrow());
        } else {
            ErrorThrower::TypeError(thrower, c"Argument 0 must be a buffer source".as_ptr(), rt::va!());
            *ret = UniqueArray::<u8, *const u8>::base_new_b2129();
            return;
        }
    }
    if length == 0 {
        ErrorThrower::CompileError(thrower, c"BufferSource argument is empty".as_ptr(), rt::va!());
        *ret = UniqueArray::<u8, *const u8>::base_new_b2129();
        return;
    }
    if length > max_length {
        // The spec requires a CompileError for implementation-defined limits, see
        // https://webassembly.github.io/spec/js-api/index.html#limits.
        ErrorThrower::CompileError(
            thrower,
            c"buffer source exceeds maximum size of %zu (is %zu)".as_ptr(),
            rt::va!(max_length, length),
        );
        *ret = UniqueArray::<u8, *const u8>::base_new_b2129();
        return;
    }
    // Use relaxed reads (and writes, which is unnecessary here) to avoid TSan
    // reports in case the buffer is shared and is being modified concurrently.
    let mut result = rt::room!(UniqueArray<u8, *mut u8>);
    UniqueArray::<u8, *mut u8>::base_NewForOverwrite_usize_e4919(&raw mut result, length);
    let _result = rt::guard(&raw mut result);
    Relaxed_Memcpy(UniqueArray::<u8, *mut u8>::begin(&raw const result) as *mut i8, start as *const i8, length);
    UniqueArray::<u8, *const u8>::base_ctor_T_79_7626b(ret, &raw mut result);
}

pub unsafe fn GetAndCopyFirstArgumentAsBytes(
    ret: *mut UniqueArray<u8, *const u8>,
    info: *const FunctionCallbackInfo<Value>,
    max_length: usize,
    thrower: *mut ErrorThrower,
) {
    GetAndCopyArgumentAsBytes(
        ret,
        Utils::OpenDirectHandle_Data_ptr(
            Local::<Value>::op_deref(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 0)) as *const Data,
            false,
        ),
        max_length,
        thrower,
    );
}

pub unsafe fn ImportsAsMaybeReceiver(ffi: DirectHandle<Object>) -> MaybeDirectHandle<JSReceiver> {
    if IsUndefined(ffi.internal_op_deref_const_1a7e3()) {
        return MaybeDirectHandle::<JSReceiver>::new();
    }
    MaybeDirectHandle::<JSReceiver>::new_T_259::<JSReceiver>(internal_Cast_T_SourceLocation_520_cef79::<
        Object,
        JSReceiver,
    >(ffi, SourceLocation::CurrentIfDebug()))
}

/// This class resolves the result of WebAssembly.compile. It just places the
/// compilation result in the supplied {promise}.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncCompilationResolver_vtable {
    pub OnCompilationSucceeded: unsafe fn(*mut AsyncCompilationResolver, usize),
    pub OnCompilationFailed: unsafe fn(*mut AsyncCompilationResolver, usize),
    pub destroy: unsafe fn(*mut AsyncCompilationResolver),
    pub delete: unsafe fn(*mut AsyncCompilationResolver),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncCompilationResolver {
    pub base: CompilationResultResolver,
    pub finished_: bool,
    pub isolate_: *mut crate::include::v8_isolate::Isolate,
    pub context_: Global<Context>,
    pub promise_resolver_: Global<Promise_Resolver>,
}

pub static AsyncCompilationResolver_VTABLE: rt::Const<(rt::VTable<AsyncCompilationResolver_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: AsyncCompilationResolver_vtable {
            OnCompilationSucceeded: |p0, p1| unsafe {
                AsyncCompilationResolver::OnCompilationSucceeded(p0, rt::same_bytes(p1))
            },
            OnCompilationFailed: |p0, p1| unsafe {
                AsyncCompilationResolver::OnCompilationFailed(p0, rt::same_bytes(p1))
            },
            destroy: AsyncCompilationResolver::dtor,
            delete: |p0| unsafe {
                AsyncCompilationResolver::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl AsyncCompilationResolver {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const AsyncCompilationResolver_VTABLE.0.0.slots as *const rt::Table;
        Global::<Promise_Resolver>::dtor(&raw mut (*this).promise_resolver_);
        Global::<Context>::dtor(&raw mut (*this).context_);
        CompilationResultResolver::dtor(this as *mut CompilationResultResolver);
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut crate::include::v8_isolate::Isolate,
        context: Local<Context>,
        promise_resolver: Local<Promise_Resolver>,
    ) {
        *(this as *mut CompilationResultResolver) = CompilationResultResolver::new();
        (*this).base.vptr = &raw const AsyncCompilationResolver_VTABLE.0.0.slots as *const rt::Table;
        (*this).finished_ = false;
        (*this).isolate_ = isolate;
        (*this).context_ = Global::<Context>::new_Isolate_ptr_T_367(isolate, context);
        (*this).promise_resolver_ = Global::<Promise_Resolver>::new_Isolate_ptr_T_367(isolate, promise_resolver);
        PersistentBase::<Context>::SetWeak(&raw mut (*this).context_.base);
        PersistentBase::<Promise_Resolver>::AnnotateStrongRetainer(
            &raw mut (*this).promise_resolver_.base,
            AsyncCompilationResolver_kGlobalPromiseHandle.p() as *const i8,
        );
    }

    #[inline]
    pub unsafe fn OnCompilationSucceeded(this: *mut Self, result: DirectHandle<WasmModuleObject>) {
        if (*this).finished_ {
            return;
        }
        (*this).finished_ = true;
        if (*this).context_.base.base.IsEmpty() {
            return;
        }
        let callback = Isolate::wasm_async_resolve_promise_callback((*this).isolate_ as *const Isolate);
        rt::check!(callback.is_some(), V8_Fatal, c"callback");
        rt::known(callback)(
            (*this).isolate_,
            rt::same_bytes(PersistentBase::<Context>::Get(&raw const (*this).context_.base, (*this).isolate_)),
            rt::same_bytes(PersistentBase::<Promise_Resolver>::Get(
                &raw const (*this).promise_resolver_.base,
                (*this).isolate_,
            )),
            rt::same_bytes(Utils::ToLocal_DirectHandle_Object(internal_Cast_T_SourceLocation_520_cef79::<
                WasmModuleObject,
                Object,
            >(result, SourceLocation::CurrentIfDebug()))),
            wasm_async_success::kSuccess,
        );
    }

    #[inline]
    pub unsafe fn OnCompilationFailed(this: *mut Self, error_reason: DirectHandle<JSAny>) {
        if (*this).finished_ {
            return;
        }
        (*this).finished_ = true;
        if (*this).context_.base.base.IsEmpty() {
            return;
        }
        let callback = Isolate::wasm_async_resolve_promise_callback((*this).isolate_ as *const Isolate);
        rt::check!(callback.is_some(), V8_Fatal, c"callback");
        rt::known(callback)(
            (*this).isolate_,
            rt::same_bytes(PersistentBase::<Context>::Get(&raw const (*this).context_.base, (*this).isolate_)),
            rt::same_bytes(PersistentBase::<Promise_Resolver>::Get(
                &raw const (*this).promise_resolver_.base,
                (*this).isolate_,
            )),
            rt::same_bytes(Utils::ToLocal_DirectHandle_Object(DirectHandle::<Object>::new_T_669::<JSAny>(
                error_reason,
            ))),
            wasm_async_success::kFail,
        );
    }
}

pub static AsyncCompilationResolver_kGlobalPromiseHandle: rt::Const<[i8; 35]> =
    rt::Const::new(rt::chars(b"AsyncCompilationResolver::promise_"));

/// This class resolves the result of WebAssembly.instantiate(module, imports).
/// It just places the instantiation result in the supplied {promise}.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstantiateModuleResultResolver_vtable {
    pub OnInstantiationSucceeded: unsafe fn(*mut InstantiateModuleResultResolver, usize),
    pub OnInstantiationFailed: unsafe fn(*mut InstantiateModuleResultResolver, usize),
    pub destroy: unsafe fn(*mut InstantiateModuleResultResolver),
    pub delete: unsafe fn(*mut InstantiateModuleResultResolver),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstantiateModuleResultResolver {
    pub base: InstantiationResultResolver,
    pub isolate_: *mut crate::include::v8_isolate::Isolate,
    pub context_: Global<Context>,
    pub promise_resolver_: Global<Promise_Resolver>,
}

pub static InstantiateModuleResultResolver_VTABLE: rt::Const<(rt::VTable<InstantiateModuleResultResolver_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: InstantiateModuleResultResolver_vtable {
            OnInstantiationSucceeded: |p0, p1| unsafe {
                InstantiateModuleResultResolver::OnInstantiationSucceeded(p0, rt::same_bytes(p1))
            },
            OnInstantiationFailed: |p0, p1| unsafe {
                InstantiateModuleResultResolver::OnInstantiationFailed(p0, rt::same_bytes(p1))
            },
            destroy: InstantiateModuleResultResolver::dtor,
            delete: |p0| unsafe {
                InstantiateModuleResultResolver::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl InstantiateModuleResultResolver {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const InstantiateModuleResultResolver_VTABLE.0.0.slots as *const rt::Table;
        Global::<Promise_Resolver>::dtor(&raw mut (*this).promise_resolver_);
        Global::<Context>::dtor(&raw mut (*this).context_);
        InstantiationResultResolver::dtor(this as *mut InstantiationResultResolver);
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut crate::include::v8_isolate::Isolate,
        context: Local<Context>,
        promise_resolver: Local<Promise_Resolver>,
    ) {
        *(this as *mut InstantiationResultResolver) = InstantiationResultResolver::new();
        (*this).base.vptr = &raw const InstantiateModuleResultResolver_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_ = isolate;
        (*this).context_ = Global::<Context>::new_Isolate_ptr_T_367(isolate, context);
        (*this).promise_resolver_ = Global::<Promise_Resolver>::new_Isolate_ptr_T_367(isolate, promise_resolver);
        PersistentBase::<Context>::SetWeak(&raw mut (*this).context_.base);
        PersistentBase::<Promise_Resolver>::AnnotateStrongRetainer(
            &raw mut (*this).promise_resolver_.base,
            InstantiateModuleResultResolver_kGlobalPromiseHandle.p() as *const i8,
        );
    }

    #[inline]
    pub unsafe fn OnInstantiationSucceeded(this: *mut Self, instance: DirectHandle<WasmInstanceObject>) {
        if (*this).context_.base.base.IsEmpty() {
            return;
        }
        let callback = Isolate::wasm_async_resolve_promise_callback((*this).isolate_ as *const Isolate);
        rt::check!(!callback.is_none(), V8_Fatal, c"(callback) != nullptr");
        rt::known(callback)(
            (*this).isolate_,
            rt::same_bytes(PersistentBase::<Context>::Get(&raw const (*this).context_.base, (*this).isolate_)),
            rt::same_bytes(PersistentBase::<Promise_Resolver>::Get(
                &raw const (*this).promise_resolver_.base,
                (*this).isolate_,
            )),
            rt::same_bytes(Utils::ToLocal_DirectHandle_Object(internal_Cast_T_SourceLocation_520_cef79::<
                WasmInstanceObject,
                Object,
            >(
                instance, SourceLocation::CurrentIfDebug()
            ))),
            wasm_async_success::kSuccess,
        );
    }

    #[inline]
    pub unsafe fn OnInstantiationFailed(this: *mut Self, error_reason: DirectHandle<JSAny>) {
        if (*this).context_.base.base.IsEmpty() {
            return;
        }
        Self::FailInstantiation(
            (*this).isolate_,
            PersistentBase::<Context>::Get(&raw const (*this).context_.base, (*this).isolate_),
            PersistentBase::<Promise_Resolver>::Get(&raw const (*this).promise_resolver_.base, (*this).isolate_),
            Utils::ToLocal_DirectHandle_Object(DirectHandle::<Object>::new_T_669::<JSAny>(error_reason)),
        );
    }

    #[inline]
    pub unsafe fn FailInstantiation(
        isolate: *mut crate::include::v8_isolate::Isolate,
        context: Local<Context>,
        promise_resolver: Local<Promise_Resolver>,
        error: Local<Value>,
    ) {
        let callback = Isolate::wasm_async_resolve_promise_callback(isolate as *const Isolate);
        rt::check!(!callback.is_none(), V8_Fatal, c"(callback) != nullptr");
        rt::known(callback)(
            isolate,
            rt::same_bytes(context),
            rt::same_bytes(promise_resolver),
            rt::same_bytes(error),
            wasm_async_success::kFail,
        );
    }
}

pub static InstantiateModuleResultResolver_kGlobalPromiseHandle: rt::Const<[i8; 42]> =
    rt::Const::new(rt::chars(b"InstantiateModuleResultResolver::promise_"));

/// This class resolves the result of WebAssembly.instantiate(bytes, imports).
/// For that it creates a new {JSObject} which contains both the provided
/// {WasmModuleObject} and the resulting {WebAssemblyInstanceObject} itself.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstantiateBytesResultResolver_vtable {
    pub OnInstantiationSucceeded: unsafe fn(*mut InstantiateBytesResultResolver, usize),
    pub OnInstantiationFailed: unsafe fn(*mut InstantiateBytesResultResolver, usize),
    pub destroy: unsafe fn(*mut InstantiateBytesResultResolver),
    pub delete: unsafe fn(*mut InstantiateBytesResultResolver),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstantiateBytesResultResolver {
    pub base: InstantiationResultResolver,
    pub isolate_: *mut crate::include::v8_isolate::Isolate,
    pub context_: Global<Context>,
    pub promise_resolver_: Global<Promise_Resolver>,
    pub module_: Global<Value>,
}

pub static InstantiateBytesResultResolver_VTABLE: rt::Const<(rt::VTable<InstantiateBytesResultResolver_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: InstantiateBytesResultResolver_vtable {
            OnInstantiationSucceeded: |p0, p1| unsafe {
                InstantiateBytesResultResolver::OnInstantiationSucceeded(p0, rt::same_bytes(p1))
            },
            OnInstantiationFailed: |p0, p1| unsafe {
                InstantiateBytesResultResolver::OnInstantiationFailed(p0, rt::same_bytes(p1))
            },
            destroy: InstantiateBytesResultResolver::dtor,
            delete: |p0| unsafe {
                InstantiateBytesResultResolver::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl InstantiateBytesResultResolver {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const InstantiateBytesResultResolver_VTABLE.0.0.slots as *const rt::Table;
        Global::<Value>::dtor(&raw mut (*this).module_);
        Global::<Promise_Resolver>::dtor(&raw mut (*this).promise_resolver_);
        Global::<Context>::dtor(&raw mut (*this).context_);
        InstantiationResultResolver::dtor(this as *mut InstantiationResultResolver);
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut crate::include::v8_isolate::Isolate,
        context: Local<Context>,
        promise_resolver: Local<Promise_Resolver>,
        module: Local<Value>,
    ) {
        *(this as *mut InstantiationResultResolver) = InstantiationResultResolver::new();
        (*this).base.vptr = &raw const InstantiateBytesResultResolver_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_ = isolate;
        (*this).context_ = Global::<Context>::new_Isolate_ptr_T_367(isolate, context);
        (*this).promise_resolver_ = Global::<Promise_Resolver>::new_Isolate_ptr_T_367(isolate, promise_resolver);
        (*this).module_ = Global::<Value>::new_Isolate_ptr_T_367(isolate, module);
        PersistentBase::<Context>::SetWeak(&raw mut (*this).context_.base);
        PersistentBase::<Promise_Resolver>::AnnotateStrongRetainer(
            &raw mut (*this).promise_resolver_.base,
            InstantiateBytesResultResolver_kGlobalPromiseHandle.p() as *const i8,
        );
        PersistentBase::<Value>::AnnotateStrongRetainer(
            &raw mut (*this).module_.base,
            InstantiateBytesResultResolver_kGlobalModuleHandle.p() as *const i8,
        );
    }

    #[inline]
    pub unsafe fn OnInstantiationSucceeded(this: *mut Self, instance: DirectHandle<WasmInstanceObject>) {
        if (*this).context_.base.base.IsEmpty() {
            return;
        }
        let i_isolate = (*this).isolate_ as *mut Isolate;
        // The result is a JSObject with 2 fields which contain the
        // WasmInstanceObject and the WasmModuleObject.
        let result = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObject(
            Isolate::factory(i_isolate),
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::object_function(i_isolate)),
            allocation_type::kYoung,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        JSObject::AddProperty(
            i_isolate,
            result,
            c"module".as_ptr(),
            Utils::OpenDirectHandle_Data_ptr(
                Local::<Value>::op_deref(&PersistentBase::<Value>::Get(
                    &raw const (*this).module_.base,
                    (*this).isolate_,
                )) as *const Data,
                false,
            ),
            NONE,
        );
        JSObject::AddProperty(
            i_isolate,
            result,
            c"instance".as_ptr(),
            DirectHandle::<Object>::new_T_669::<WasmInstanceObject>(instance),
            NONE,
        );
        let callback = Isolate::wasm_async_resolve_promise_callback(i_isolate);
        rt::check!(callback.is_some(), V8_Fatal, c"callback");
        rt::known(callback)(
            (*this).isolate_,
            rt::same_bytes(PersistentBase::<Context>::Get(&raw const (*this).context_.base, (*this).isolate_)),
            rt::same_bytes(PersistentBase::<Promise_Resolver>::Get(
                &raw const (*this).promise_resolver_.base,
                (*this).isolate_,
            )),
            rt::same_bytes(Local::<Value>::new_T_373::<crate::include::v8_object::Object>(
                Utils::ToLocal_DirectHandle_JSObject(result),
            )),
            wasm_async_success::kSuccess,
        );
    }

    #[inline]
    pub unsafe fn OnInstantiationFailed(this: *mut Self, error_reason: DirectHandle<JSAny>) {
        if (*this).context_.base.base.IsEmpty() {
            return;
        }
        let callback = Isolate::wasm_async_resolve_promise_callback((*this).isolate_ as *const Isolate);
        rt::check!(callback.is_some(), V8_Fatal, c"callback");
        rt::known(callback)(
            (*this).isolate_,
            rt::same_bytes(PersistentBase::<Context>::Get(&raw const (*this).context_.base, (*this).isolate_)),
            rt::same_bytes(PersistentBase::<Promise_Resolver>::Get(
                &raw const (*this).promise_resolver_.base,
                (*this).isolate_,
            )),
            rt::same_bytes(Utils::ToLocal_DirectHandle_Object(DirectHandle::<Object>::new_T_669::<JSAny>(
                error_reason,
            ))),
            wasm_async_success::kFail,
        );
    }
}

pub static InstantiateBytesResultResolver_kGlobalPromiseHandle: rt::Const<[i8; 41]> =
    rt::Const::new(rt::chars(b"InstantiateBytesResultResolver::promise_"));

pub static InstantiateBytesResultResolver_kGlobalModuleHandle: rt::Const<[i8; 40]> =
    rt::Const::new(rt::chars(b"InstantiateBytesResultResolver::module_"));

/// This class is the {CompilationResultResolver} for
/// WebAssembly.instantiate(bytes, imports). When compilation finishes,
/// {AsyncInstantiate} is started on the compilation result.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncInstantiateCompileResultResolver_vtable {
    pub OnCompilationSucceeded: unsafe fn(*mut AsyncInstantiateCompileResultResolver, usize),
    pub OnCompilationFailed: unsafe fn(*mut AsyncInstantiateCompileResultResolver, usize),
    pub destroy: unsafe fn(*mut AsyncInstantiateCompileResultResolver),
    pub delete: unsafe fn(*mut AsyncInstantiateCompileResultResolver),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncInstantiateCompileResultResolver {
    pub base: CompilationResultResolver,
    pub finished_: bool,
    pub isolate_: *mut crate::include::v8_isolate::Isolate,
    pub context_: Global<Context>,
    pub promise_resolver_: Global<Promise_Resolver>,
    pub imports_: Global<Value>,
}

pub static AsyncInstantiateCompileResultResolver_VTABLE: rt::Const<(
    rt::VTable<AsyncInstantiateCompileResultResolver_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AsyncInstantiateCompileResultResolver_vtable {
        OnCompilationSucceeded: |p0, p1| unsafe {
            AsyncInstantiateCompileResultResolver::OnCompilationSucceeded(p0, rt::same_bytes(p1))
        },
        OnCompilationFailed: |p0, p1| unsafe {
            AsyncInstantiateCompileResultResolver::OnCompilationFailed(p0, rt::same_bytes(p1))
        },
        destroy: AsyncInstantiateCompileResultResolver::dtor,
        delete: |p0| unsafe {
            AsyncInstantiateCompileResultResolver::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl AsyncInstantiateCompileResultResolver {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const AsyncInstantiateCompileResultResolver_VTABLE.0.0.slots as *const rt::Table;
        Global::<Value>::dtor(&raw mut (*this).imports_);
        Global::<Promise_Resolver>::dtor(&raw mut (*this).promise_resolver_);
        Global::<Context>::dtor(&raw mut (*this).context_);
        CompilationResultResolver::dtor(this as *mut CompilationResultResolver);
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut crate::include::v8_isolate::Isolate,
        context: Local<Context>,
        promise_resolver: Local<Promise_Resolver>,
        imports: Local<Value>,
    ) {
        *(this as *mut CompilationResultResolver) = CompilationResultResolver::new();
        (*this).base.vptr = &raw const AsyncInstantiateCompileResultResolver_VTABLE.0.0.slots as *const rt::Table;
        (*this).finished_ = false;
        (*this).isolate_ = isolate;
        (*this).context_ = Global::<Context>::new_Isolate_ptr_T_367(isolate, context);
        (*this).promise_resolver_ = Global::<Promise_Resolver>::new_Isolate_ptr_T_367(isolate, promise_resolver);
        (*this).imports_ = Global::<Value>::new_Isolate_ptr_T_367(isolate, imports);
        PersistentBase::<Context>::SetWeak(&raw mut (*this).context_.base);
        PersistentBase::<Promise_Resolver>::AnnotateStrongRetainer(
            &raw mut (*this).promise_resolver_.base,
            AsyncInstantiateCompileResultResolver_kGlobalPromiseHandle.p() as *const i8,
        );
        PersistentBase::<Value>::AnnotateStrongRetainer(
            &raw mut (*this).imports_.base,
            AsyncInstantiateCompileResultResolver_kGlobalImportsHandle.p() as *const i8,
        );
    }

    #[inline]
    pub unsafe fn OnCompilationSucceeded(this: *mut Self, result: DirectHandle<WasmModuleObject>) {
        if (*this).finished_ {
            return;
        }
        (*this).finished_ = true;
        WasmEngine::AsyncInstantiate(
            GetWasmEngine(),
            (*this).isolate_ as *mut Isolate,
            unique_ptr_InstantiationResultResolver::__Cr_new_T_192_5224d::<InstantiateBytesResultResolver>(
                &mut rt::scoped({
                    let a_1 = PersistentBase::<Context>::Get(&raw const (*this).context_.base, (*this).isolate_);
                    let a_2 = PersistentBase::<Promise_Resolver>::Get(
                        &raw const (*this).promise_resolver_.base,
                        (*this).isolate_,
                    );
                    make_unique_InstantiateBytesResultResolver_0(
                        (*this).isolate_,
                        a_1,
                        a_2,
                        Utils::ToLocal_DirectHandle_Object(internal_Cast_T_SourceLocation_520_cef79::<
                            WasmModuleObject,
                            Object,
                        >(
                            result, SourceLocation::CurrentIfDebug()
                        )),
                    )
                })
                .0,
            ),
            result,
            ImportsAsMaybeReceiver(Utils::OpenDirectHandle_Data_ptr(
                Local::<Value>::op_deref(&PersistentBase::<Value>::Get(
                    &raw const (*this).imports_.base,
                    (*this).isolate_,
                )) as *const Data,
                false,
            )),
        );
    }

    #[inline]
    pub unsafe fn OnCompilationFailed(this: *mut Self, error_reason: DirectHandle<JSAny>) {
        if (*this).finished_ {
            return;
        }
        (*this).finished_ = true;
        if (*this).context_.base.base.IsEmpty() {
            return;
        }
        let callback = Isolate::wasm_async_resolve_promise_callback((*this).isolate_ as *const Isolate);
        rt::check!(callback.is_some(), V8_Fatal, c"callback");
        rt::known(callback)(
            (*this).isolate_,
            rt::same_bytes(PersistentBase::<Context>::Get(&raw const (*this).context_.base, (*this).isolate_)),
            rt::same_bytes(PersistentBase::<Promise_Resolver>::Get(
                &raw const (*this).promise_resolver_.base,
                (*this).isolate_,
            )),
            rt::same_bytes(Utils::ToLocal_DirectHandle_Object(DirectHandle::<Object>::new_T_669::<JSAny>(
                error_reason,
            ))),
            wasm_async_success::kFail,
        );
    }
}

pub static AsyncInstantiateCompileResultResolver_kGlobalPromiseHandle: rt::Const<[i8; 48]> =
    rt::Const::new(rt::chars(b"AsyncInstantiateCompileResultResolver::promise_"));

pub static AsyncInstantiateCompileResultResolver_kGlobalImportsHandle: rt::Const<[i8; 47]> =
    rt::Const::new(rt::chars(b"AsyncInstantiateCompileResultResolver::module_"));

/// Web IDL: '[EnforceRange] unsigned long'
/// https://heycam.github.io/webidl/#EnforceRange
pub unsafe fn EnforceUint32(
    argument_name: *const i8,
    v: DirectHandle<Object>,
    isolate: *mut Isolate,
    thrower: *mut ErrorThrower,
) -> __Cr_optional_15d95<u32> {
    let mut num = DirectHandle_Number::new();
    if !Object::ToNumber_Object_DirectHandle(isolate, v).internal_ToHandle_T_const_282_87837(&raw mut num) {
        return __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt);
    }
    let double_number = Object::NumberValue_Tagged_Number(num.internal_op_deref_const_8c205());
    if !isfinite_f64(double_number) {
        ErrorThrower::TypeError(thrower, c"%s must be convertible to a valid number".as_ptr(), rt::va!(argument_name));
        return __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt);
    }
    if double_number < 0.0 {
        ErrorThrower::TypeError(thrower, c"%s must be non-negative".as_ptr(), rt::va!(argument_name));
        return __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt);
    }
    if double_number > u32::MAX as f64 {
        ErrorThrower::TypeError(thrower, c"%s must be in the unsigned long range".as_ptr(), rt::va!(argument_name));
        return __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt);
    }
    __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(rt::f64_to_u32(double_number))
}

/// First step of AddressValueToU64, for addrtype == "i64".
pub unsafe fn EnforceBigIntUint64(
    argument_name: *const i8,
    v: DirectHandle<Object>,
    isolate: *mut Isolate,
    thrower: *mut ErrorThrower,
) -> __Cr_optional_15d95<usize> {
    let mut bigint = DirectHandle::<BigInt>::new();
    if !BigInt::FromObject_DirectHandle(isolate, v).internal_ToHandle_T_const_282_87837(&raw mut bigint) {
        return __Cr_optional_15d95::<usize>::__Cr_new_nullopt_t_17fdb(nullopt);
    }
    let mut lossless = false;
    let result = BigInt::AsUint64(bigint.op_arrow().internal_op_arrow_const_e867b().op_arrow(), &raw mut lossless);
    if !lossless {
        ErrorThrower::TypeError(thrower, c"%s must be in u64 range".as_ptr(), rt::va!(argument_name));
        return __Cr_optional_15d95::<usize>::__Cr_new_nullopt_t_17fdb(nullopt);
    }
    __Cr_optional_15d95::<usize>::__Cr_new_T_389_124fd(result)
}

/// The enum values need to match "WasmCompilationMethod" in
/// tools/metrics/histograms/enums.xml.
pub type CompilationMethod = u32;
pub const kSyncCompilation: CompilationMethod = 0;
pub const kAsyncCompilation: CompilationMethod = 1;
pub const kStreamingCompilation: CompilationMethod = 2;
pub const kAsyncInstantiation: CompilationMethod = 3;
pub const kStreamingInstantiation: CompilationMethod = 4;

pub unsafe fn RecordCompilationMethod(isolate: *mut Isolate, method: CompilationMethod) {
    Histogram::AddSample(Counters::wasm_compilation_method(Isolate::counters(isolate)), method as i32);
}

/// A scope object with accessors and destructor DCHECKs to be used in
/// implementations of Wasm JS-API methods.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmJSApiScope {
    pub callback_info_: *const FunctionCallbackInfo<Value>,
    pub isolate_: *mut Isolate,
    pub handle_scope_: HandleScope,
    pub thrower_: ErrorThrower,
}

impl rt::Destroy for WasmJSApiScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmJSApiScope) { WasmJSApiScope::dtor(this) }
}

impl WasmJSApiScope {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ErrorThrower::dtor(&raw mut (*this).thrower_);
        HandleScope::dtor(&raw mut (*this).handle_scope_);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, callback_info: *const FunctionCallbackInfo<Value>, api_name: *const i8) {
        (*this).callback_info_ = callback_info;
        (*this).isolate_ = FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(callback_info) as *mut Isolate;
        (*this).handle_scope_ = HandleScope::new((*this).isolate_);
        ErrorThrower::ctor(&raw mut (*this).thrower_, (*this).isolate_, api_name);
    }

    #[inline]
    pub unsafe fn callback_info(this: *mut Self) -> *const FunctionCallbackInfo<Value> { (*this).callback_info_ }

    #[inline]
    pub unsafe fn api_name(this: *const Self) -> *const i8 { ErrorThrower::context_name(&raw const (*this).thrower_) }

    #[inline]
    pub unsafe fn thrower(this: *mut Self) -> *mut ErrorThrower { &raw mut (*this).thrower_ }

    #[inline]
    pub unsafe fn isolate_and_thrower(this: *mut Self) -> pair<*mut Isolate, *mut ErrorThrower> {
        pair::<*mut Isolate, *mut ErrorThrower>::__Cr_new_T_T_141_d5787((*this).isolate_, &raw mut (*this).thrower_)
    }

    /// Accessor for all essential fields. To be decomposed into individual aliases
    /// via structured binding.
    #[inline]
    pub unsafe fn isolates_and_thrower(this: *mut Self) -> tuple_Isolate_ptr_b82d {
        tuple_Isolate_ptr_b82d::new_Isolate_ptr_24d1(
            Self::v8_isolate(this),
            (*this).isolate_,
            &raw mut (*this).thrower_,
        )
    }

    #[inline]
    pub unsafe fn v8_isolate(this: *const Self) -> *mut crate::include::v8_isolate::Isolate {
        (*this).isolate_ as *mut crate::include::v8_isolate::Isolate
    }
}

/// Equivalent to WasmJSApiScope for Wasm constructors, which are implemented as
/// CPP builtins rather than v8::FunctionCallbacks.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmJSConstructorScope {
    pub isolate_: *mut Isolate,
    pub handle_scope_: HandleScope,
    pub thrower_: ErrorThrower,
}

impl rt::Destroy for WasmJSConstructorScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmJSConstructorScope) { WasmJSConstructorScope::dtor(this) }
}

impl WasmJSConstructorScope {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ErrorThrower::dtor(&raw mut (*this).thrower_);
        HandleScope::dtor(&raw mut (*this).handle_scope_);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, api_name: *const i8) {
        (*this).isolate_ = isolate;
        (*this).handle_scope_ = HandleScope::new(isolate);
        ErrorThrower::ctor(&raw mut (*this).thrower_, isolate, api_name);
    }

    #[inline]
    pub unsafe fn AssertException(this: *const Self) -> Tagged_Object {
        Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr((*this).isolate_).exception().base.base.base,
        )
    }

    #[inline]
    pub unsafe fn thrower(this: *mut Self) -> *mut ErrorThrower { &raw mut (*this).thrower_ }
}

/// Check that the constructor was invoked with `new`. This is separate from
/// GetDerivedMap below because argument validation (which can observably call
/// user JS) must happen before reading `new.target.prototype` in GetDerivedMap.
pub unsafe fn CheckConstructCall(args: BuiltinArguments, thrower: *mut ErrorThrower, name: *const i8) -> bool {
    if IsUndefined_Tagged_HeapObject(args.new_target().internal_op_deref_const_34859()) {
        ErrorThrower::TypeError(thrower, c"%s must be invoked with 'new'".as_ptr(), rt::va!(name));
        return false;
    }
    true
}

/// Compute the initial or derived map from `target` and `new.target`.
/// Requires CheckConstructCall to have succeeded first.
pub unsafe fn GetDerivedMap(isolate: *mut Isolate, args: BuiltinArguments) -> MaybeDirectHandle<Map> {
    MaybeDirectHandle::<Map>::internal_new_T_271_1b3f5(JSFunction::GetDerivedMap(
        isolate,
        DirectHandle::<JSFunction>::internal_new_T_674_f08ef(args.target()),
        DirectHandle::<JSReceiver>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
            HeapObject,
            JSReceiver,
        >(
            args.new_target(), SourceLocation::CurrentIfDebug()
        )),
    ))
}

/// Adapter to invoke the embedder-supplied Wasm module/instance callback (or
/// the deprecated v8::ExtensionCallback, which expects a
/// v8::FunctionCallbackInfo) from a CPP constructor builtin.
/// Returns true if the callback handled the call (by throwing an exception) and
/// the caller should abort, or false if normal execution should proceed.
/// TODO(crbug.com/572830550): Remove deprecated_callback once embedders have
/// migrated to WasmModuleCallback / WasmInstanceCallback.
pub unsafe fn InvokeWasmEmbedderCallback(
    isolate: *mut Isolate,
    callback: Option<unsafe fn(*mut crate::include::v8_isolate::Isolate, usize) -> bool>,
    deprecated_callback: Option<unsafe fn(*const FunctionCallbackInfo<Value>) -> bool>,
    args: BuiltinArguments,
) -> bool {
    let arg0 = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1));
    if !callback.is_none()
        && rt::known(callback)(
            isolate as *mut crate::include::v8_isolate::Isolate,
            rt::same_bytes(Utils::ToLocal_DirectHandle_Object(arg0)),
        )
    {
        return true;
    }
    if deprecated_callback.is_none() {
        return false;
    }
    // Synthesize a minimal FunctionCallbackInfo with argc, isolate, and arg0.
    let mut values: [usize; (FunctionCallbackArguments::kFirstJSArgumentIndex + 1) as usize] =
        [0; (FunctionCallbackArguments::kFirstJSArgumentIndex + 1) as usize];
    values[0] = 1;
    values[5] = isolate as usize;
    values[10] = arg0.internal_op_deref_const_1a7e3().base.ptr();
    rt::known(deprecated_callback)(&raw mut values as *const FunctionCallbackInfo<Value>)
}

/// WebAssembly.compile(bytes, options) -> Promise
pub unsafe fn WebAssemblyCompileImpl(info: *const FunctionCallbackInfo<Value>) {
    rt::local!(js_api_scope, WasmJSApiScope);
    WasmJSApiScope::ctor(js_api_scope, info, c"WebAssembly.compile()".as_ptr());
    let _js_api_scope = rt::guard(js_api_scope);
    let mut parts = WasmJSApiScope::isolates_and_thrower(js_api_scope);
    let isolate = get_0_Isolate_ptr_f68e(&raw mut parts);
    let i_isolate = get_1_Isolate_ptr_48a1(&raw mut parts);
    let thrower = get_2_Isolate_ptr_b21c(&raw mut parts);
    RecordCompilationMethod(*i_isolate, kAsyncCompilation);
    let context = crate::include::v8_isolate::Isolate::GetCurrentContext(*isolate);
    let mut promise_resolver = Local::<Promise_Resolver>::new();
    if !MaybeLocal::<Promise_Resolver>::v8_ToLocal_T_const_756_2b9e9(
        &Promise_Resolver::New(context),
        &raw mut promise_resolver,
    ) {
        return;
    }
    let promise = Promise_Resolver::GetPromise(Local::<Promise_Resolver>::op_arrow(&raw const promise_resolver));
    ReturnValue::<Value>::Set_T::<Promise>(
        &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
        >(info),
        promise,
    );
    let p_1 = rt::operator_new(size_of::<AsyncCompilationResolver>()) as *mut AsyncCompilationResolver;
    AsyncCompilationResolver::ctor(p_1, *isolate, context, promise_resolver);
    let mut resolver =
        shared_ptr::<CompilationResultResolver, *mut CompilationResultResolver>::new_AsyncCompilationResolver_0(p_1);
    let _resolver = rt::guard(&raw mut resolver);
    let native_context = DirectHandle::<NativeContext>::internal_new_T_674_f08ef(Isolate::native_context(*i_isolate));
    if !IsWasmCodegenAllowed(*i_isolate, native_context) {
        let error = ErrorStringForCodegen(
            *i_isolate,
            DirectHandle::<crate::src::objects::contexts::Context>::new_T_669::<NativeContext>(native_context),
        );
        ErrorThrower::CompileError(
            thrower,
            c"%s".as_ptr(),
            rt::va!(
                rt::scoped(String_::ToCString(
                    error.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    std::ptr::null_mut::<usize>()
                ))
                .0
                .get()
            ),
        );
        let this_2 = resolver.op_arrow();
        ((**(this_2 as *const *const CompilationResultResolver_vtable)).OnCompilationFailed)(
            this_2,
            rt::same_bytes(DirectHandle::<JSAny>::new_T_669::<JSObject>(ErrorThrower::Reify(thrower))),
        );
        return;
    }
    rt::local!(bytes, UniqueArray<u8, *const u8>);
    GetAndCopyFirstArgumentAsBytes(bytes, info, max_module_size(), thrower);
    let _bytes = rt::guard(bytes);
    if UniqueArray::<u8, *const u8>::empty(bytes) {
        let this_3 = resolver.op_arrow();
        ((**(this_3 as *const *const CompilationResultResolver_vtable)).OnCompilationFailed)(
            this_3,
            rt::same_bytes(DirectHandle::<JSAny>::new_T_669::<JSObject>(ErrorThrower::Reify(thrower))),
        );
        return;
    }
    let enabled_features = WasmEnabledFeatures::FromIsolate(*i_isolate);
    rt::local!(compile_imports, CompileTimeImports);
    WasmJs::CompileTimeImportsFromArgument(
        compile_imports,
        Utils::OpenDirectHandle_Data_ptr(
            Local::<Value>::op_deref(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 1)) as *const Data,
            false,
        ),
        *i_isolate,
        enabled_features,
    );
    let _compile_imports = rt::guard(compile_imports);
    if Isolate::has_exception(*i_isolate) {
        if Isolate::is_execution_terminating(*i_isolate) {
            return;
        }
        let exception = DirectHandle::<JSAny>::internal_new_T_Isolate_ptr_654e3(
            internal_Cast_Tagged_Object_SourceLocation_520_4a3b5::<JSAny>(
                Isolate::exception(*i_isolate),
                SourceLocation::CurrentIfDebug(),
            ),
            *i_isolate,
        );
        Isolate::clear_exception(*i_isolate);
        let this_4 = resolver.op_arrow();
        ((**(this_4 as *const *const CompilationResultResolver_vtable)).OnCompilationFailed)(
            this_4,
            rt::same_bytes(exception),
        );
        return;
    }
    {
        rt::temp!(t_5, CompileTimeImports);
        rt::temp!(t_6, UniqueArray<u8, *const u8>);
        WasmEngine::AsyncCompile(
            GetWasmEngine(),
            *i_isolate,
            enabled_features,
            {
                CompileTimeImports::wasm_ctor_CompileTimeImports_ref_30145(t_5.p(), compile_imports);
                t_5.live()
            },
            shared_ptr::<CompilationResultResolver, *mut CompilationResultResolver>::__Cr_new_T_8c1f9(
                &raw mut resolver,
            ),
            {
                UniqueArray::<u8, *const u8>::base_ctor_T_79_54fb1(t_6.p(), bytes);
                t_6.live()
            },
            WasmJSApiScope::api_name(js_api_scope),
        );
    }
}

pub unsafe fn WasmStreamingCallbackForTesting(info: *const FunctionCallbackInfo<Value>) {
    rt::local!(js_api_scope, WasmJSApiScope);
    WasmJSApiScope::ctor(js_api_scope, info, c"WebAssembly.compile()".as_ptr());
    let _js_api_scope = rt::guard(js_api_scope);
    let thrower = WasmJSApiScope::thrower(js_api_scope);
    let mut streaming = WasmStreaming::Unpack(
        FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info),
        FunctionCallbackInfo::<Value>::DataV2::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kTargetIndex },
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info),
    );
    let _streaming = rt::guard(&raw mut streaming);
    // We don't check the buffer length up front, to allow d8 to test that the
    // streaming decoder implementation handles overly large inputs correctly.
    let unlimited: usize = usize::MAX;
    rt::local!(bytes, UniqueArray<u8, *const u8>);
    GetAndCopyFirstArgumentAsBytes(bytes, info, unlimited, thrower);
    let _bytes = rt::guard(bytes);
    if UniqueArray::<u8, *const u8>::empty(bytes) {
        WasmStreaming::Abort(
            streaming.op_arrow(),
            MaybeLocal::<Value>::v8_new_T_741_5ce1d::<crate::include::v8_object::Object>(
                Utils::ToLocal_DirectHandle_JSObject(ErrorThrower::Reify(thrower)),
            ),
        );
        return;
    }
    WasmStreaming::OnBytesReceived(
        streaming.op_arrow(),
        UniqueArray::<u8, *const u8>::begin(bytes),
        UniqueArray::<u8, *const u8>::size(bytes),
    );
    WasmStreaming::Finish(
        streaming.op_arrow(),
        &mut rt::scoped(
            __Cr_function_703b7::<*const __policy_storage, *mut WasmStreaming_ModuleCachingInterface>::__Cr_new_5da57(),
        )
        .0,
    );
    rt::check!(!ErrorThrower::error(thrower), V8_Fatal, c"!thrower.error()");
}

pub unsafe fn WasmStreamingStartCallback(info: *const FunctionCallbackInfo<Value>) {
    let isolate = FunctionCallbackInfo::<Value>::GetIsolate::<
        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
    >(info) as *mut Isolate;
    let managed = internal_Cast_T_SourceLocation_520_cef79::<Object, CppGCManaged<WasmStreaming>>(
        Utils::OpenDirectHandle_Data_ptr(
            Local::<Data>::op_deref(&FunctionCallbackInfo::<Value>::DataV2::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kTargetIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info)),
            false,
        ),
        SourceLocation::CurrentIfDebug(),
    );
    if !rt::scoped(CppGCManaged::<WasmStreaming>::get::<{ TypeIdForManaged::<WasmStreaming>::internal_value_0d20c }>(
        managed.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
    ))
    .0
    .__Cr_to_bool_const_8afed()
    {
        return;
    }
    rt::known(Isolate::wasm_streaming_callback(isolate))(info);
}

pub unsafe fn WasmStreamingPromiseFailedCallback(info: *const FunctionCallbackInfo<Value>) {
    let mut streaming = WasmStreaming::Unpack(
        FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info),
        FunctionCallbackInfo::<Value>::DataV2::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kTargetIndex },
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info),
    );
    let _streaming = rt::guard(&raw mut streaming);
    if !streaming.__Cr_to_bool_const_8afed() {
        return;
    }
    WasmStreaming::Abort(
        streaming.op_arrow(),
        MaybeLocal::<Value>::v8_new_T_741_65e77(FunctionCallbackInfo::<Value>::op_index::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info, 0)),
    );
}

pub unsafe fn StartAsyncCompilationWithResolver(
    js_api_scope: *mut WasmJSApiScope,
    response_or_promise: Local<Value>,
    options_arg: DirectHandle<Object>,
    mut resolver: shared_ptr<CompilationResultResolver, *mut CompilationResultResolver>,
) {
    let _resolver = rt::guard(&raw mut resolver);
    let mut parts = WasmJSApiScope::isolates_and_thrower(js_api_scope);
    let isolate = get_0_Isolate_ptr_f68e(&raw mut parts);
    let i_isolate = get_1_Isolate_ptr_48a1(&raw mut parts);
    let thrower = get_2_Isolate_ptr_b21c(&raw mut parts);
    let context = crate::include::v8_isolate::Isolate::GetCurrentContext(*isolate);
    let native_context = DirectHandle::<NativeContext>::internal_new_T_674_f08ef(Isolate::native_context(*i_isolate));
    if !IsWasmCodegenAllowed(*i_isolate, native_context) {
        let error = ErrorStringForCodegen(
            *i_isolate,
            DirectHandle::<crate::src::objects::contexts::Context>::new_T_669::<NativeContext>(native_context),
        );
        ErrorThrower::CompileError(
            thrower,
            c"%s".as_ptr(),
            rt::va!(
                rt::scoped(String_::ToCString(
                    error.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    std::ptr::null_mut::<usize>()
                ))
                .0
                .get()
            ),
        );
        let this_1 = resolver.op_arrow();
        ((**(this_1 as *const *const CompilationResultResolver_vtable)).OnCompilationFailed)(
            this_1,
            rt::same_bytes(DirectHandle::<JSAny>::new_T_669::<JSObject>(ErrorThrower::Reify(thrower))),
        );
        return;
    }
    let enabled_features = WasmEnabledFeatures::FromIsolate(*i_isolate);
    rt::local!(compile_imports, CompileTimeImports);
    WasmJs::CompileTimeImportsFromArgument(compile_imports, options_arg, *i_isolate, enabled_features);
    let _compile_imports = rt::guard(compile_imports);
    if Isolate::has_exception(*i_isolate) {
        if Isolate::is_execution_terminating(*i_isolate) {
            return;
        }
        let exception = DirectHandle::<JSAny>::internal_new_T_Isolate_ptr_654e3(
            internal_Cast_Tagged_Object_SourceLocation_520_4a3b5::<JSAny>(
                Isolate::exception(*i_isolate),
                SourceLocation::CurrentIfDebug(),
            ),
            *i_isolate,
        );
        Isolate::clear_exception(*i_isolate);
        let this_2 = resolver.op_arrow();
        ((**(this_2 as *const *const CompilationResultResolver_vtable)).OnCompilationFailed)(
            this_2,
            rt::same_bytes(exception),
        );
        return;
    }
    // Allocate the streaming decoder in a CppGCManaged so we can pass it to the
    // embedder.
    let mut streaming = make_shared_WasmStreaming_fe6d(
        &mut rt::scoped(make_unique_d337(
            *i_isolate,
            WasmJSApiScope::api_name(js_api_scope),
            compile_imports,
            &raw mut resolver,
        ))
        .0,
    );
    let _streaming = rt::guard(&raw mut streaming);
    let data = DirectHandle::<CppGCManaged<WasmStreaming>>::internal_new_T_674_f08ef(
        CppGCManaged::<WasmStreaming>::Create_shared_ptr_WasmStreaming(
            *i_isolate,
            0,
            shared_ptr::<WasmStreaming, *mut WasmStreaming>::__Cr_new_T_d58d3(streaming),
            allocation_type::kYoung,
        ),
    );
    let callback_data = Utils::Convert::<Object, Data>(internal_Cast_T_SourceLocation_520_cef79::<
        CppGCManaged<WasmStreaming>,
        Object,
    >(data, SourceLocation::CurrentIfDebug()));
    let mut compile_callback = Local::<Function>::new();
    let mut reject_callback = Local::<Function>::new();
    if !MaybeLocal::<Function>::v8_ToLocal_T_const_756_2b9e9(
        &Function::New(
            context,
            Some(WasmStreamingStartCallback),
            callback_data,
            1,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
        ),
        &raw mut compile_callback,
    ) || !MaybeLocal::<Function>::v8_ToLocal_T_const_756_2b9e9(
        &Function::New(
            context,
            Some(WasmStreamingPromiseFailedCallback),
            callback_data,
            1,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
        ),
        &raw mut reject_callback,
    ) {
        return;
    }
    // The parameter may be of type {Response} or of type {Promise<Response>}.
    // Treat either case of parameter as Promise.resolve(parameter)
    // as per https://www.w3.org/2001/tag/doc/promises-guide#resolve-arguments

    // Ending with:
    //    return Promise.resolve(parameter).then(compile_callback);
    let mut input_resolver = Local::<Promise_Resolver>::new();
    if !MaybeLocal::<Promise_Resolver>::v8_ToLocal_T_const_756_2b9e9(
        &Promise_Resolver::New(context),
        &raw mut input_resolver,
    ) || Promise_Resolver::Resolve(
        Local::<Promise_Resolver>::op_arrow(&raw const input_resolver),
        context,
        response_or_promise,
    )
    .v8_IsNothing_const_179c1()
    {
        return;
    }
    // Calling `then` on the promise can fail if the user monkey-patched stuff,
    // see https://crbug.com/374820218 / https://crbug.com/396461004.
    // If this does not fail, then the {compile_callback} will start streaming
    // compilation, which will eventually resolve the promise we set as result
    // value.
    if Promise::Then_Local_Function(
        Local::<Promise>::op_arrow(&Promise_Resolver::GetPromise(Local::<Promise_Resolver>::op_arrow(
            &raw const input_resolver,
        ))),
        context,
        compile_callback,
        reject_callback,
    )
    .IsEmpty()
    {
        WasmStreaming::Abort(streaming.op_arrow(), MaybeLocal::<Value>::new());
    }
}

/// WebAssembly.compileStreaming(Response | Promise<Response>, options)
///   -> Promise<WebAssembly.Module>
pub unsafe fn WebAssemblyCompileStreaming(info: *const FunctionCallbackInfo<Value>) {
    rt::local!(js_api_scope, WasmJSApiScope);
    WasmJSApiScope::ctor(js_api_scope, info, c"WebAssembly.compileStreaming()".as_ptr());
    let _js_api_scope = rt::guard(js_api_scope);
    let mut parts = WasmJSApiScope::isolates_and_thrower(js_api_scope);
    let isolate = get_0_Isolate_ptr_f68e(&raw mut parts);
    let i_isolate = get_1_Isolate_ptr_48a1(&raw mut parts);
    RecordCompilationMethod(*i_isolate, kStreamingCompilation);
    let context = crate::include::v8_isolate::Isolate::GetCurrentContext(*isolate);
    // Create and assign the return value of this function.
    let mut promise_resolver = Local::<Promise_Resolver>::new();
    if !MaybeLocal::<Promise_Resolver>::v8_ToLocal_T_const_756_2b9e9(
        &Promise_Resolver::New(context),
        &raw mut promise_resolver,
    ) {
        return;
    }
    let promise = Promise_Resolver::GetPromise(Local::<Promise_Resolver>::op_arrow(&raw const promise_resolver));
    ReturnValue::<Value>::Set_T::<Promise>(
        &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
        >(info),
        promise,
    );
    // Prepare the CompilationResultResolver for the compilation.
    let mut resolver = make_shared_c6fe(*isolate, context, promise_resolver);
    let _resolver = rt::guard(&raw mut resolver);
    StartAsyncCompilationWithResolver(
        js_api_scope,
        FunctionCallbackInfo::<Value>::op_index::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info, 0),
        Utils::OpenDirectHandle_Data_ptr(
            Local::<Value>::op_deref(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 1)) as *const Data,
            false,
        ),
        shared_ptr::<CompilationResultResolver, *mut CompilationResultResolver>::__Cr_new_T_407_d4e4d::<
            AsyncCompilationResolver,
        >(resolver),
    );
}

/// WebAssembly.validate(bytes, options) -> bool
pub unsafe fn WebAssemblyValidateImpl(info: *const FunctionCallbackInfo<Value>) {
    rt::local!(js_api_scope, WasmJSApiScope);
    WasmJSApiScope::ctor(js_api_scope, info, c"WebAssembly.validate()".as_ptr());
    let _js_api_scope = rt::guard(js_api_scope);
    let mut parts = WasmJSApiScope::isolate_and_thrower(js_api_scope);
    let isolate = __Cr_get_T_610_8d36b::<*mut Isolate, *mut ErrorThrower>(&raw mut parts);
    let thrower = __Cr_get_T_610_df36d::<Isolate, ErrorThrower>(&raw mut parts);
    let mut return_value = FunctionCallbackInfo::<Value>::GetReturnValue::<
        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
    >(info);
    // Always copy. Even if the buffer isn't shared,
    // {WasmJs::CompileTimeImportsFromArgument} could detach it.
    rt::local!(bytes, UniqueArray<u8, *const u8>);
    GetAndCopyFirstArgumentAsBytes(bytes, info, max_module_size(), thrower);
    let _bytes = rt::guard(bytes);
    if UniqueArray::<u8, *const u8>::empty(bytes) {
        // Propagate anything except wasm exceptions.
        if !ErrorThrower::wasm_error(thrower) {
            return;
        }
        // Clear wasm exceptions; return false instead.
        ErrorThrower::Reset(thrower);
        ReturnValue::<Value>::Set_bool(&raw mut return_value, false);
        return;
    }
    let enabled_features = WasmEnabledFeatures::FromIsolate(*isolate);
    rt::local!(compile_imports, CompileTimeImports);
    WasmJs::CompileTimeImportsFromArgument(
        compile_imports,
        Utils::OpenDirectHandle_Data_ptr(
            Local::<Value>::op_deref(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 1)) as *const Data,
            false,
        ),
        *isolate,
        enabled_features,
    );
    let _compile_imports = rt::guard(compile_imports);
    if Isolate::has_exception(*isolate) {
        if Isolate::is_execution_terminating(*isolate) {
            return;
        }
        Isolate::clear_exception(*isolate);
        ReturnValue::<Value>::Set_bool(&raw mut return_value, false);
        return;
    }
    let validated: bool = {
        rt::temp!(t_1, CompileTimeImports);
        WasmEngine::SyncValidate(
            GetWasmEngine(),
            *isolate,
            enabled_features,
            {
                CompileTimeImports::wasm_ctor_CompileTimeImports_ref_30145(t_1.p(), compile_imports);
                t_1.live()
            },
            base_Vector_d161b::<u8>::base_new_T_59_857cb(UniqueArray::<u8, *const u8>::base_as_span_const_38485(bytes)),
        )
    };
    ReturnValue::<Value>::Set_bool(&raw mut return_value, validated);
}

/// new WebAssembly.Module(bytes, options) -> WebAssembly.Module
pub unsafe fn Builtin_Impl_WebAssemblyModule(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    rt::local!(js_api_scope, WasmJSConstructorScope);
    WasmJSConstructorScope::ctor(js_api_scope, isolate, c"WebAssembly.Module()".as_ptr());
    let _js_api_scope = rt::guard(js_api_scope);
    let thrower = WasmJSConstructorScope::thrower(js_api_scope);
    if InvokeWasmEmbedderCallback(
        isolate,
        Isolate::wasm_module_callback(isolate),
        Isolate::deprecated_wasm_module_callback(isolate),
        args,
    ) {
        return WasmJSConstructorScope::AssertException(js_api_scope);
    }
    RecordCompilationMethod(isolate, kSyncCompilation);
    if !CheckConstructCall(args, thrower, c"WebAssembly.Module".as_ptr()) {
        return WasmJSConstructorScope::AssertException(js_api_scope);
    }
    let native_context = DirectHandle::<NativeContext>::internal_new_T_674_f08ef(Isolate::native_context(isolate));
    if !IsWasmCodegenAllowed(isolate, native_context) {
        let error = ErrorStringForCodegen(
            isolate,
            DirectHandle::<crate::src::objects::contexts::Context>::new_T_669::<NativeContext>(native_context),
        );
        ErrorThrower::CompileError(
            thrower,
            c"%s".as_ptr(),
            rt::va!(
                rt::scoped(String_::ToCString(
                    error.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    std::ptr::null_mut::<usize>()
                ))
                .0
                .get()
            ),
        );
        return WasmJSConstructorScope::AssertException(js_api_scope);
    }
    rt::local!(bytes, UniqueArray<u8, *const u8>);
    GetAndCopyArgumentAsBytes(
        bytes,
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
        max_module_size(),
        thrower,
    );
    let _bytes = rt::guard(bytes);
    if UniqueArray::<u8, *const u8>::empty(bytes) {
        return WasmJSConstructorScope::AssertException(js_api_scope);
    }
    let enabled_features = WasmEnabledFeatures::FromIsolate(isolate);
    rt::local!(compile_imports, CompileTimeImports);
    WasmJs::CompileTimeImportsFromArgument(
        compile_imports,
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 2)),
        isolate,
        enabled_features,
    );
    let _compile_imports = rt::guard(compile_imports);
    if Isolate::has_exception(isolate) {
        // TODO(14179): Does this need different error message handling?
        return WasmJSConstructorScope::AssertException(js_api_scope);
    }
    let mut map = DirectHandle::<Map>::new();
    if !GetDerivedMap(isolate, args).internal_ToHandle_T_const_282_87837(&raw mut map) {
        return WasmJSConstructorScope::AssertException(js_api_scope);
    }
    let mut module_obj = DirectHandle::<WasmModuleObject>::new();
    if {
        rt::temp!(t_1, CompileTimeImports);
        rt::temp!(t_2, UniqueArray<u8, *const u8>);
        !WasmEngine::SyncCompile(
            GetWasmEngine(),
            isolate,
            enabled_features,
            {
                CompileTimeImports::wasm_ctor_CompileTimeImports_ref_30145(t_1.p(), compile_imports);
                t_1.live()
            },
            thrower,
            {
                UniqueArray::<u8, *const u8>::base_ctor_T_79_54fb1(t_2.p(), bytes);
                t_2.live()
            },
            basic_string_view::<i8, char_traits_i8>::new(),
            MaybeDirectHandle::<Map>::new_T_259::<Map>(map),
        )
        .internal_ToHandle_T_const_282_87837(&raw mut module_obj)
    } {
        return WasmJSConstructorScope::AssertException(js_api_scope);
    }
    Tagged_Object::new_TaggedImpl_1_usize(module_obj.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    pub unsafe fn WebAssemblyModule(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // new WebAssembly.Module(bytes, options) -> WebAssembly.Module
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_WebAssemblyModule(args, isolate).base.ptr()
    }
}

/// WebAssembly.Module.imports(module) -> Array<Import>
pub unsafe fn WebAssemblyModuleImportsImpl(info: *const FunctionCallbackInfo<Value>) {
    rt::local!(js_api_scope, WasmJSApiScope);
    WasmJSApiScope::ctor(js_api_scope, info, c"WebAssembly.Module.imports()".as_ptr());
    let _js_api_scope = rt::guard(js_api_scope);
    let mut parts = WasmJSApiScope::isolate_and_thrower(js_api_scope);
    let isolate = __Cr_get_T_610_8d36b::<*mut Isolate, *mut ErrorThrower>(&raw mut parts);
    let thrower = __Cr_get_T_610_df36d::<Isolate, ErrorThrower>(&raw mut parts);
    let mut module_object = DirectHandle::<WasmModuleObject>::new();
    if !GetFirstArgumentAsModule(info, thrower).internal_ToHandle_T_const_282_87837(&raw mut module_object) {
        return;
    }
    let imports = GetImports(*isolate, module_object);
    ReturnValue::<Value>::Set_T::<Array>(
        &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
        >(info),
        Utils::ToLocal_DirectHandle_JSArray(imports),
    );
}

/// WebAssembly.Module.exports(module) -> Array<Export>
pub unsafe fn WebAssemblyModuleExportsImpl(info: *const FunctionCallbackInfo<Value>) {
    rt::local!(js_api_scope, WasmJSApiScope);
    WasmJSApiScope::ctor(js_api_scope, info, c"WebAssembly.Module.exports()".as_ptr());
    let _js_api_scope = rt::guard(js_api_scope);
    let mut parts = WasmJSApiScope::isolate_and_thrower(js_api_scope);
    let isolate = __Cr_get_T_610_8d36b::<*mut Isolate, *mut ErrorThrower>(&raw mut parts);
    let thrower = __Cr_get_T_610_df36d::<Isolate, ErrorThrower>(&raw mut parts);
    let mut module_object = DirectHandle::<WasmModuleObject>::new();
    if !GetFirstArgumentAsModule(info, thrower).internal_ToHandle_T_const_282_87837(&raw mut module_object) {
        return;
    }
    let exports = GetExports(*isolate, module_object);
    ReturnValue::<Value>::Set_T::<Array>(
        &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
        >(info),
        Utils::ToLocal_DirectHandle_JSArray(exports),
    );
}

/// WebAssembly.Module.customSections(module, name) -> Array<Section>
pub unsafe fn WebAssemblyModuleCustomSectionsImpl(info: *const FunctionCallbackInfo<Value>) {
    rt::local!(js_api_scope, WasmJSApiScope);
    WasmJSApiScope::ctor(js_api_scope, info, c"WebAssembly.Module.customSections()".as_ptr());
    let _js_api_scope = rt::guard(js_api_scope);
    let mut parts = WasmJSApiScope::isolate_and_thrower(js_api_scope);
    let isolate = __Cr_get_T_610_8d36b::<*mut Isolate, *mut ErrorThrower>(&raw mut parts);
    let thrower = __Cr_get_T_610_df36d::<Isolate, ErrorThrower>(&raw mut parts);
    let mut module_object = DirectHandle::<WasmModuleObject>::new();
    if !GetFirstArgumentAsModule(info, thrower).internal_ToHandle_T_const_282_87837(&raw mut module_object) {
        return;
    }
    let custom_section_name = Utils::OpenDirectHandle_Data_ptr(
        Local::<Value>::op_deref(&FunctionCallbackInfo::<Value>::op_index::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info, 1)) as *const Data,
        false,
    );
    if IsUndefined(custom_section_name.internal_op_deref_const_1a7e3()) {
        ErrorThrower::TypeError(thrower, c"Argument 1 is required".as_ptr(), rt::va!());
        return;
    }
    let mut name = DirectHandle::<String_>::new();
    if !Object::ToString_Object_DirectHandle(*isolate, custom_section_name)
        .internal_ToHandle_T_const_282_87837(&raw mut name)
    {
        return;
    }
    let custom_sections = GetCustomSections(*isolate, module_object, name, thrower);
    if ErrorThrower::error(thrower) {
        return;
    }
    ReturnValue::<Value>::Set_T::<Array>(
        &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
        >(info),
        Utils::ToLocal_DirectHandle_JSArray(custom_sections),
    );
}

/// new WebAssembly.Instance(module, imports) -> WebAssembly.Instance
pub unsafe fn Builtin_Impl_WebAssemblyInstance(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    rt::local!(js_api_scope, WasmJSConstructorScope);
    WasmJSConstructorScope::ctor(js_api_scope, isolate, c"WebAssembly.Instance()".as_ptr());
    let _js_api_scope = rt::guard(js_api_scope);
    let thrower = WasmJSConstructorScope::thrower(js_api_scope);
    RecordCompilationMethod(isolate, kAsyncInstantiation);
    Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kWebAssemblyInstantiation);
    if InvokeWasmEmbedderCallback(
        isolate,
        Isolate::wasm_instance_callback(isolate),
        Isolate::deprecated_wasm_instance_callback(isolate),
        args,
    ) {
        return WasmJSConstructorScope::AssertException(js_api_scope);
    }
    if !CheckConstructCall(args, thrower, c"WebAssembly.Instance".as_ptr()) {
        return WasmJSConstructorScope::AssertException(js_api_scope);
    }
    let mut module_object = DirectHandle::<WasmModuleObject>::new();
    if !GetArgumentAsModule(DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)), thrower)
        .internal_ToHandle_T_const_282_87837(&raw mut module_object)
    {
        return WasmJSConstructorScope::AssertException(js_api_scope);
    }
    let ffi = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 2));
    if !IsUndefined(ffi.internal_op_deref_const_1a7e3()) && !IsJSReceiver(ffi.internal_op_deref_const_1a7e3()) {
        ErrorThrower::TypeError(thrower, c"Argument 1 must be an object".as_ptr(), rt::va!());
        return WasmJSConstructorScope::AssertException(js_api_scope);
    }
    let mut map = DirectHandle::<Map>::new();
    if !GetDerivedMap(isolate, args).internal_ToHandle_T_const_282_87837(&raw mut map) {
        return WasmJSConstructorScope::AssertException(js_api_scope);
    }
    let mut instance_obj = DirectHandle::<WasmInstanceObject>::new();
    if !WasmEngine::SyncInstantiate(
        GetWasmEngine(),
        isolate,
        thrower,
        module_object,
        ImportsAsMaybeReceiver(ffi),
        MaybeDirectHandle::<Map>::new_T_259::<Map>(map),
    )
    .internal_ToHandle_T_const_282_87837(&raw mut instance_obj)
    {
        return WasmJSConstructorScope::AssertException(js_api_scope);
    }
    Tagged_Object::new_TaggedImpl_1_usize(instance_obj.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    pub unsafe fn WebAssemblyInstance(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // new WebAssembly.Instance(module, imports) -> WebAssembly.Instance
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_WebAssemblyInstance(args, isolate).base.ptr()
    }
}

/// WebAssembly.instantiateStreaming(
///     Response | Promise<Response> [, imports [, options]])
///   -> Promise<ResultObject>
/// (where ResultObject has a "module" and an "instance" field)
pub unsafe fn WebAssemblyInstantiateStreaming(info: *const FunctionCallbackInfo<Value>) {
    rt::local!(js_api_scope, WasmJSApiScope);
    WasmJSApiScope::ctor(js_api_scope, info, c"WebAssembly.instantiateStreaming()".as_ptr());
    let _js_api_scope = rt::guard(js_api_scope);
    let mut parts = WasmJSApiScope::isolates_and_thrower(js_api_scope);
    let isolate = get_0_Isolate_ptr_f68e(&raw mut parts);
    let i_isolate = get_1_Isolate_ptr_48a1(&raw mut parts);
    let thrower = get_2_Isolate_ptr_b21c(&raw mut parts);
    RecordCompilationMethod(*i_isolate, kStreamingInstantiation);
    Isolate::CountUsage(*i_isolate, crate::include::v8_isolate::Isolate::kWebAssemblyInstantiation);
    let context = crate::include::v8_isolate::Isolate::GetCurrentContext(*isolate);
    // Create and assign the return value of this function.
    let mut result_resolver = Local::<Promise_Resolver>::new();
    if !MaybeLocal::<Promise_Resolver>::v8_ToLocal_T_const_756_2b9e9(
        &Promise_Resolver::New(context),
        &raw mut result_resolver,
    ) {
        return;
    }
    let promise = Promise_Resolver::GetPromise(Local::<Promise_Resolver>::op_arrow(&raw const result_resolver));
    ReturnValue::<Value>::Set_T::<Promise>(
        &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
        >(info),
        promise,
    );
    // If info.Length < 2, this will be undefined - see FunctionCallbackInfo.
    let ffi = Utils::OpenDirectHandle_Data_ptr(
        Local::<Value>::op_deref(&FunctionCallbackInfo::<Value>::op_index::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info, 1)) as *const Data,
        false,
    );
    if !IsUndefined(ffi.internal_op_deref_const_1a7e3()) && !IsJSReceiver(ffi.internal_op_deref_const_1a7e3()) {
        ErrorThrower::TypeError(thrower, c"Argument 1 must be an object".as_ptr(), rt::va!());
        InstantiateModuleResultResolver::FailInstantiation(
            *isolate,
            context,
            result_resolver,
            Local::<Value>::new_T_373::<crate::include::v8_object::Object>(Utils::ToLocal_DirectHandle_JSObject(
                ErrorThrower::Reify(thrower),
            )),
        );
        return;
    }
    let mut compilation_resolver = make_shared_7b50(
        *isolate,
        context,
        result_resolver,
        FunctionCallbackInfo::<Value>::op_index::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info, 1),
    );
    let _compilation_resolver = rt::guard(&raw mut compilation_resolver);
    StartAsyncCompilationWithResolver(
        js_api_scope,
        FunctionCallbackInfo::<Value>::op_index::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info, 0),
        Utils::OpenDirectHandle_Data_ptr(
            Local::<Value>::op_deref(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 2)) as *const Data,
            false,
        ),
        shared_ptr::<CompilationResultResolver, *mut CompilationResultResolver>::__Cr_new_T_418_2498b::<
            AsyncInstantiateCompileResultResolver,
        >(&raw mut compilation_resolver),
    );
}

pub unsafe fn MakeInternalFixedArray_Local_Context_1909(
    isolate: *mut Isolate,
    args: Local<Context>,
    args_3: Local<Promise_Resolver>,
    args_4: Local<Value>,
) -> Local<FixedArray> {
    let mut fixed_array = DirectHandle::<crate::src::objects::fixed_array::FixedArray>::internal_new_T_674_f08ef(
        FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            3,
            allocation_type::kYoung,
            AllocationHint::new(),
        ),
    );
    let mut index: u32 = 0;
    let add =
        MakeInternalFixedArray_Local_Context_1909_Lambda { fixed_array: &raw mut fixed_array, index: &raw mut index };
    MakeInternalFixedArray_Local_Context_1909_Lambda::call(&raw const add, Local::<Data>::new_T_373::<Context>(args));
    MakeInternalFixedArray_Local_Context_1909_Lambda::call(
        &raw const add,
        Local::<Data>::new_T_373::<Promise_Resolver>(args_3),
    );
    MakeInternalFixedArray_Local_Context_1909_Lambda::call(&raw const add, Local::<Data>::new_T_373::<Value>(args_4));
    Utils::FixedArrayToLocal(fixed_array)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeInternalFixedArray_Local_Context_1909_Lambda {
    pub fixed_array: *mut DirectHandle<crate::src::objects::fixed_array::FixedArray>,
    pub index: *mut u32,
}

impl MakeInternalFixedArray_Local_Context_1909_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, obj: Local<Data>) {
        TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
            (*(*this).fixed_array).op_arrow().internal_op_arrow_const_e867b().op_arrow()
                as *mut TaggedArrayBase_FixedArray_Object,
            {
                let v_1 = *(*this).index;
                *(*this).index = v_1.wrapping_add(1);
                v_1
            },
            Utils::OpenDirectHandle_Data_ptr(Local::<Data>::op_deref(&raw const obj), false)
                .internal_op_deref_const_1a7e3(),
            kDefaultMode,
        );
    }
}

/// WebAssembly.instantiate(module, imports) -> WebAssembly.Instance
/// WebAssembly.instantiate(bytes, imports, options) ->
///     {module: WebAssembly.Module, instance: WebAssembly.Instance}
pub unsafe fn WebAssemblyInstantiateImpl(info: *const FunctionCallbackInfo<Value>) {
    rt::local!(js_api_scope, WasmJSApiScope);
    WasmJSApiScope::ctor(js_api_scope, info, c"WebAssembly.instantiate()".as_ptr());
    let _js_api_scope = rt::guard(js_api_scope);
    let mut parts = WasmJSApiScope::isolates_and_thrower(js_api_scope);
    let isolate = get_0_Isolate_ptr_f68e(&raw mut parts);
    let i_isolate = get_1_Isolate_ptr_48a1(&raw mut parts);
    let thrower = get_2_Isolate_ptr_b21c(&raw mut parts);
    Isolate::CountUsage(*i_isolate, crate::include::v8_isolate::Isolate::kWebAssemblyInstantiation);
    let context = crate::include::v8_isolate::Isolate::GetCurrentContext(*isolate);
    let mut instantiation_promise_resolver = Local::<Promise_Resolver>::new();
    if !MaybeLocal::<Promise_Resolver>::v8_ToLocal_T_const_756_2b9e9(
        &Promise_Resolver::New(context),
        &raw mut instantiation_promise_resolver,
    ) {
        return;
    }
    let instantiation_promise =
        Promise_Resolver::GetPromise(Local::<Promise_Resolver>::op_arrow(&raw const instantiation_promise_resolver));
    ReturnValue::<Value>::Set_T::<Promise>(
        &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
        >(info),
        instantiation_promise,
    );
    let first_arg = Utils::OpenDirectHandle_Data_ptr(
        Local::<Value>::op_deref(&FunctionCallbackInfo::<Value>::op_index::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info, 0)) as *const Data,
        false,
    );
    if !IsJSObject(first_arg.internal_op_deref_const_1a7e3()) {
        ErrorThrower::TypeError(
            thrower,
            c"Argument 0 must be a buffer source or a WebAssembly.Module object".as_ptr(),
            rt::va!(),
        );
        InstantiateModuleResultResolver::FailInstantiation(
            *isolate,
            context,
            instantiation_promise_resolver,
            Local::<Value>::new_T_373::<crate::include::v8_object::Object>(Utils::ToLocal_DirectHandle_JSObject(
                ErrorThrower::Reify(thrower),
            )),
        );
        return;
    }
    // If info.Length < 2, this will be undefined - see FunctionCallbackInfo.
    let ffi = Utils::OpenDirectHandle_Data_ptr(
        Local::<Value>::op_deref(&FunctionCallbackInfo::<Value>::op_index::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info, 1)) as *const Data,
        false,
    );
    if !IsUndefined(ffi.internal_op_deref_const_1a7e3()) && !IsJSReceiver(ffi.internal_op_deref_const_1a7e3()) {
        ErrorThrower::TypeError(thrower, c"Argument 1 must be an object".as_ptr(), rt::va!());
        InstantiateModuleResultResolver::FailInstantiation(
            *isolate,
            context,
            instantiation_promise_resolver,
            Local::<Value>::new_T_373::<crate::include::v8_object::Object>(Utils::ToLocal_DirectHandle_JSObject(
                ErrorThrower::Reify(thrower),
            )),
        );
        return;
    }
    if IsWasmModuleObject(first_arg.internal_op_deref_const_1a7e3()) {
        let module_obj = internal_Cast_T_SourceLocation_520_cef79::<Object, WasmModuleObject>(
            first_arg,
            SourceLocation::CurrentIfDebug(),
        );
        let p_1 =
            rt::operator_new(size_of::<InstantiateModuleResultResolver>()) as *mut InstantiateModuleResultResolver;
        InstantiateModuleResultResolver::ctor(p_1, *isolate, context, instantiation_promise_resolver);
        let mut resolver = unique_ptr_InstantiationResultResolver::new_165(p_1 as *mut InstantiationResultResolver);
        let _resolver = rt::guard(&raw mut resolver);
        WasmEngine::AsyncInstantiate(
            GetWasmEngine(),
            *i_isolate,
            unique_ptr_InstantiationResultResolver::new(&raw mut resolver),
            module_obj,
            ImportsAsMaybeReceiver(ffi),
        );
        return;
    }
    rt::local!(bytes, UniqueArray<u8, *const u8>);
    GetAndCopyFirstArgumentAsBytes(bytes, info, max_module_size(), thrower);
    let _bytes = rt::guard(bytes);
    if UniqueArray::<u8, *const u8>::empty(bytes) {
        InstantiateModuleResultResolver::FailInstantiation(
            *isolate,
            context,
            instantiation_promise_resolver,
            Local::<Value>::new_T_373::<crate::include::v8_object::Object>(Utils::ToLocal_DirectHandle_JSObject(
                ErrorThrower::Reify(thrower),
            )),
        );
        return;
    }
    // The first parameter is a buffer source. We start a compilation, and then
    // chain the instantiation to that.
    let mut compilation_promise_resolver = Local::<Promise_Resolver>::new();
    if !MaybeLocal::<Promise_Resolver>::v8_ToLocal_T_const_756_2b9e9(
        &Promise_Resolver::New(context),
        &raw mut compilation_promise_resolver,
    ) {
        return;
    }
    let compilation_promise =
        Promise_Resolver::GetPromise(Local::<Promise_Resolver>::op_arrow(&raw const compilation_promise_resolver));
    let InstantiateThenCallback = WebAssemblyInstantiateImpl_Lambda_1291 { _empty: 0 };
    let then_data = MakeInternalFixedArray_Local_Context_1909(
        *i_isolate,
        context,
        instantiation_promise_resolver,
        FunctionCallbackInfo::<Value>::op_index::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info, 1),
    );
    let mut then_callback = Local::<Function>::new();
    if !MaybeLocal::<Function>::v8_ToLocal_T_const_756_2b9e9(
        &Function::New(
            context,
            WebAssemblyInstantiateImpl_Lambda_1291::to_fn(&raw const InstantiateThenCallback),
            Local::<Data>::new_T_373::<FixedArray>(then_data),
            1,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
        ),
        &raw mut then_callback,
    ) {
        return;
    }
    let RejectInstantiation = WebAssemblyInstantiateImpl_Lambda_1333 { _empty: 0 };
    let mut reject_callback = Local::<Function>::new();
    if !MaybeLocal::<Function>::v8_ToLocal_T_const_756_2b9e9(
        &Function::New(
            context,
            WebAssemblyInstantiateImpl_Lambda_1333::to_fn(&raw const RejectInstantiation),
            Local::<Data>::new_T_373::<Promise_Resolver>(instantiation_promise_resolver),
            1,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
        ),
        &raw mut reject_callback,
    ) {
        return;
    }
    if Promise::Then_Local_Function(
        Local::<Promise>::op_arrow(&raw const compilation_promise),
        context,
        then_callback,
        reject_callback,
    )
    .IsEmpty()
    {
        return;
    }
    let p_2 = rt::operator_new(size_of::<AsyncCompilationResolver>()) as *mut AsyncCompilationResolver;
    AsyncCompilationResolver::ctor(p_2, *isolate, context, compilation_promise_resolver);
    let mut compilation_resolver =
        shared_ptr::<CompilationResultResolver, *mut CompilationResultResolver>::new_AsyncCompilationResolver_0(p_2);
    let _compilation_resolver = rt::guard(&raw mut compilation_resolver);
    // The first parameter is a buffer source, we have to check if we are allowed
    // to compile it.
    let native_context = DirectHandle::<NativeContext>::internal_new_T_674_f08ef(Isolate::native_context(*i_isolate));
    if !IsWasmCodegenAllowed(*i_isolate, native_context) {
        let error = ErrorStringForCodegen(
            *i_isolate,
            DirectHandle::<crate::src::objects::contexts::Context>::new_T_669::<NativeContext>(native_context),
        );
        ErrorThrower::CompileError(
            thrower,
            c"%s".as_ptr(),
            rt::va!(
                rt::scoped(String_::ToCString(
                    error.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    std::ptr::null_mut::<usize>()
                ))
                .0
                .get()
            ),
        );
        let this_3 = compilation_resolver.op_arrow();
        ((**(this_3 as *const *const CompilationResultResolver_vtable)).OnCompilationFailed)(
            this_3,
            rt::same_bytes(DirectHandle::<JSAny>::new_T_669::<JSObject>(ErrorThrower::Reify(thrower))),
        );
        return;
    }
    let enabled_features = WasmEnabledFeatures::FromIsolate(*i_isolate);
    rt::local!(compile_imports, CompileTimeImports);
    WasmJs::CompileTimeImportsFromArgument(
        compile_imports,
        Utils::OpenDirectHandle_Data_ptr(
            Local::<Value>::op_deref(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 2)) as *const Data,
            false,
        ),
        *i_isolate,
        enabled_features,
    );
    let _compile_imports = rt::guard(compile_imports);
    if Isolate::has_exception(*i_isolate) {
        if Isolate::is_execution_terminating(*i_isolate) {
            return;
        }
        let exception = DirectHandle::<JSAny>::internal_new_T_Isolate_ptr_654e3(
            internal_Cast_Tagged_Object_SourceLocation_520_4a3b5::<JSAny>(
                Isolate::exception(*i_isolate),
                SourceLocation::CurrentIfDebug(),
            ),
            *i_isolate,
        );
        Isolate::clear_exception(*i_isolate);
        let this_4 = compilation_resolver.op_arrow();
        ((**(this_4 as *const *const CompilationResultResolver_vtable)).OnCompilationFailed)(
            this_4,
            rt::same_bytes(exception),
        );
        return;
    }
    {
        rt::temp!(t_5, CompileTimeImports);
        rt::temp!(t_6, UniqueArray<u8, *const u8>);
        WasmEngine::AsyncCompile(
            GetWasmEngine(),
            *i_isolate,
            enabled_features,
            {
                CompileTimeImports::wasm_ctor_CompileTimeImports_ref_30145(t_5.p(), compile_imports);
                t_5.live()
            },
            shared_ptr::<CompilationResultResolver, *mut CompilationResultResolver>::__Cr_new_T_8c1f9(
                &raw mut compilation_resolver,
            ),
            {
                UniqueArray::<u8, *const u8>::base_ctor_T_79_54fb1(t_6.p(), bytes);
                t_6.live()
            },
            WasmJSApiScope::api_name(js_api_scope),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WebAssemblyInstantiateImpl_Lambda_1291 {
    pub _empty: u8,
}

impl WebAssemblyInstantiateImpl_Lambda_1291 {
    #[inline]
    pub unsafe fn __invoke(info: *const FunctionCallbackInfo<Value>) { Self::call(std::ptr::null::<Self>(), info); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*const FunctionCallbackInfo<Value>)> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, info: *const FunctionCallbackInfo<Value>) {
        let isolate2 = FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info);
        let i_isolate2 = isolate2 as *mut Isolate;
        let _scope = rt::scoped(HandleScope::new(i_isolate2));
        let data = FunctionCallbackInfo::<Value>::DataV2::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kTargetIndex },
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info)
        .v8_As_const_432_fa655::<FixedArray>();
        let context =
            FixedArray::Get(Local::<FixedArray>::op_arrow(&raw const data), 0).v8_As_const_432_fa655::<Context>();
        let promise_resolver = FixedArray::Get(Local::<FixedArray>::op_arrow(&raw const data), 1)
            .v8_As_const_432_fa655::<Value>()
            .v8_As_const_432_fa655::<Promise_Resolver>();
        let imports =
            FixedArray::Get(Local::<FixedArray>::op_arrow(&raw const data), 2).v8_As_const_432_fa655::<Value>();
        let mut module_obj = DirectHandle::<WasmModuleObject>::new();
        if !TryCast_WasmModuleObject_a2bf(
            Utils::OpenDirectHandle_Data_ptr(
                Local::<Value>::op_deref(&FunctionCallbackInfo::<Value>::op_index::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info, 0)) as *const Data,
                false,
            ),
            &raw mut module_obj,
        ) {
            let callback = Isolate::wasm_async_resolve_promise_callback(i_isolate2);
            rt::check!(callback.is_some(), V8_Fatal, c"callback");
            let error = DirectHandle::<JSObject>::internal_new_T_674_f08ef(
                Factory::NewError_DirectHandle_JSFunction_DirectHandle_String__Di(
                    Isolate::factory(i_isolate2),
                    DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::type_error_function(i_isolate2)),
                    v8_str(
                        i_isolate2,
                        c"Illegal call to WebAssembly.instantiate callback: Argument is not a WasmModuleObject"
                            .as_ptr(),
                    ),
                    DirectHandle::<Object>::new(),
                ),
            );
            rt::known(callback)(
                isolate2,
                rt::same_bytes(context),
                rt::same_bytes(promise_resolver),
                rt::same_bytes(Local::<Value>::new_T_373::<crate::include::v8_object::Object>(
                    Utils::ToLocal_DirectHandle_JSObject(error),
                )),
                wasm_async_success::kFail,
            );
            return;
        }
        WasmEngine::AsyncInstantiate(
            GetWasmEngine(),
            i_isolate2,
            unique_ptr_InstantiationResultResolver::__Cr_new_T_192_5224d::<InstantiateBytesResultResolver>(
                &mut rt::scoped(make_unique_InstantiateBytesResultResolver_0(
                    isolate2,
                    context,
                    promise_resolver,
                    FunctionCallbackInfo::<Value>::op_index::<
                        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                    >(info, 0),
                ))
                .0,
            ),
            module_obj,
            ImportsAsMaybeReceiver(Utils::OpenDirectHandle_Data_ptr(
                Local::<Value>::op_deref(&raw const imports) as *const Data,
                false,
            )),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WebAssemblyInstantiateImpl_Lambda_1333 {
    pub _empty: u8,
}

impl WebAssemblyInstantiateImpl_Lambda_1333 {
    #[inline]
    pub unsafe fn __invoke(info: *const FunctionCallbackInfo<Value>) { Self::call(std::ptr::null::<Self>(), info); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*const FunctionCallbackInfo<Value>)> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, info: *const FunctionCallbackInfo<Value>) {
        let _scope =
            rt::scoped(crate::include::v8_local_handle::HandleScope::new(FunctionCallbackInfo::<Value>::GetIsolate::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info)));
        let instantiation_promise_resolver = FunctionCallbackInfo::<Value>::DataV2::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kTargetIndex },
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info)
        .v8_As_const_432_fa655::<Value>()
        .v8_As_const_432_fa655::<Promise_Resolver>();
        Maybe::<bool>::v8_ToChecked_const_dd023(&Promise_Resolver::Reject(
            Local::<Promise_Resolver>::op_arrow(&raw const instantiation_promise_resolver),
            crate::include::v8_isolate::Isolate::GetCurrentContext(FunctionCallbackInfo::<Value>::GetIsolate::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info)),
            FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 0),
        ));
    }
}

/// {AddressValueToU64} as defined in the memory64 js-api spec.
/// Returns std::nullopt on error (exception or error set in the thrower), and
/// the address value otherwise.
pub unsafe fn AddressValueToU64(
    isolate: *mut Isolate,
    thrower: *mut ErrorThrower,
    value: DirectHandle<Object>,
    property_name: *const i8,
    address_type: AddressType,
) -> __Cr_optional_15d95<usize> {
    match address_type {
        address_type::kI32 => {
            return {
                let mut t_2 = rt::room!(__Cr_optional_15d95<u32>);
                {
                    rt::local!(v_1, __Cr_optional_15d95<usize>);
                    t_2 = EnforceUint32(property_name, value, isolate, thrower);
                    __Cr_optional_15d95::<usize>::ctor_u32_0(v_1, &raw mut t_2);
                    *v_1
                }
            };
        }
        address_type::kI64 => return EnforceBigIntUint64(property_name, value, isolate, thrower),
        _ => {}
    }
    // The enum value is coming from inside the sandbox and while the switch is
    // exhaustive, it's not guaranteed that value is one of the declared values.
    rt::fatal!(V8_Fatal, c"unreachable code")
}

/// {AddressValueToU64} plus additional bounds checks.
pub unsafe fn AddressValueToBoundedU64(
    isolate: *mut Isolate,
    thrower: *mut ErrorThrower,
    value: DirectHandle<Object>,
    property_name: *const i8,
    address_type: AddressType,
    lower_bound: usize,
    upper_bound: usize,
) -> __Cr_optional_15d95<usize> {
    let mut maybe_address_value = AddressValueToU64(isolate, thrower, value, property_name, address_type);
    if !maybe_address_value.__Cr_to_bool_const_b2e93() {
        return __Cr_optional_15d95::<usize>::__Cr_new_nullopt_t_17fdb(nullopt);
    }
    let address_value = *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut maybe_address_value);
    if address_value < lower_bound {
        ErrorThrower::RangeError(
            thrower,
            c"%s: value %lu is below the lower bound %lx".as_ptr(),
            rt::va!(property_name, address_value, lower_bound),
        );
        return __Cr_optional_15d95::<usize>::__Cr_new_nullopt_t_17fdb(nullopt);
    }
    if address_value > upper_bound {
        ErrorThrower::RangeError(
            thrower,
            c"%s: value %lu is above the upper bound %lu".as_ptr(),
            rt::va!(property_name, address_value, upper_bound),
        );
        return __Cr_optional_15d95::<usize>::__Cr_new_nullopt_t_17fdb(nullopt);
    }
    __Cr_optional_15d95::<usize>::__Cr_new_T_389_124fd(address_value)
}

/// Returns std::nullopt on error (exception or error set in the thrower).
/// The inner optional is std::nullopt if the property did not exist, and the
/// address value otherwise.
pub unsafe fn GetOptionalAddressValue(
    isolate: *mut Isolate,
    thrower: *mut ErrorThrower,
    descriptor: DirectHandle<JSReceiver>,
    property: *const i8,
    property_error_name: *const i8,
    address_type: AddressType,
    lower_bound: isize,
    upper_bound: usize,
) -> __Cr_optional_15d95<__Cr_optional_15d95<usize>> {
    let mut value = DirectHandle::<Object>::new();
    if !JSReceiver::GetProperty(isolate, descriptor, property).internal_ToHandle_T_const_35_257d1(&raw mut value) {
        return __Cr_optional_15d95::<__Cr_optional_15d95<usize>>::__Cr_new_nullopt_t_7c9c5(nullopt);
    }
    // Web IDL: dictionary presence
    // https://heycam.github.io/webidl/#dfn-present
    if IsUndefined(value.internal_op_deref_const_1a7e3()) {
        // No exception, but no value either.
        return __Cr_optional_15d95::<__Cr_optional_15d95<usize>>::__Cr_new_T_389_124fd(
            __Cr_optional_15d95::<usize>::__Cr_new_2e22f(),
        );
    }
    let mut maybe_address_value = AddressValueToBoundedU64(
        isolate,
        thrower,
        value,
        property_error_name,
        address_type,
        lower_bound as usize,
        upper_bound,
    );
    if !maybe_address_value.__Cr_to_bool_const_b2e93() {
        return __Cr_optional_15d95::<__Cr_optional_15d95<usize>>::__Cr_new_nullopt_t_7c9c5(nullopt);
    }
    __Cr_optional_15d95::<__Cr_optional_15d95<usize>>::new_usize_ref_0(
        *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut maybe_address_value),
    )
}

/// Fetch 'initial' or 'minimum' property from `descriptor`. If both are
/// provided, a TypeError is thrown.
/// Returns std::nullopt on error (exception or error set in the thrower).
pub unsafe fn GetInitialOrMinimumProperty(
    isolate: *mut Isolate,
    thrower: *mut ErrorThrower,
    descriptor: DirectHandle<JSReceiver>,
    address_type: AddressType,
    upper_bound: usize,
) -> __Cr_optional_15d95<usize> {
    let mut maybe_maybe_initial = GetOptionalAddressValue(
        isolate,
        thrower,
        descriptor,
        c"initial".as_ptr(),
        c"Property 'initial'".as_ptr(),
        address_type,
        0,
        upper_bound,
    );
    if !__Cr_optional_15d95::<__Cr_optional_15d95<usize>>::__Cr_to_bool_const_7821f(&raw const maybe_maybe_initial) {
        return __Cr_optional_15d95::<usize>::__Cr_new_nullopt_t_17fdb(nullopt);
    }
    let mut maybe_initial =
        *__Cr_optional_15d95::<__Cr_optional_15d95<usize>>::__Cr_op_deref_c7901(&raw mut maybe_maybe_initial);
    if !maybe_initial.__Cr_to_bool_const_b2e93() {
        ErrorThrower::TypeError(thrower, c"Property 'initial' is required".as_ptr(), rt::va!());
        return __Cr_optional_15d95::<usize>::__Cr_new_nullopt_t_17fdb(nullopt);
    }
    __Cr_optional_15d95::<usize>::__Cr_new_T_389_124fd(*__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(
        &raw mut maybe_initial,
    ))
}

pub unsafe fn AddressValueFromUnsigned(isolate: *mut Isolate, type_: AddressType, value: u32) -> DirectHandle<Object> {
    DirectHandle::<Object>::internal_new_T_674_f08ef(if type_ == address_type::kI64 {
        internal_Cast_T_SourceLocation_520_d4b93::<BigInt, Object>(
            BigInt::FromUint64_Isolate(isolate, value as usize, allocation_type::kYoung),
            SourceLocation::CurrentIfDebug(),
        )
    } else {
        Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
            FactoryBase::<Factory>::NewNumberFromUint::<0>(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                value,
            ),
        )
    })
}

pub unsafe fn DefaultReferenceValue(isolate: *mut Isolate, type_: ValueType) -> DirectHandle<HeapObject> {
    // Use undefined for JS type (externref) but null for wasm types as wasm does
    // not know undefined.
    if type_.base.is_reference_to(generic_kind::kExtern) {
        return DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<Undefined>(
            FactoryBase::<Factory>::internal_undefined_value_cd139(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        );
    } else if !type_.base.use_wasm_null() {
        return DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<Null>(
            FactoryBase::<Factory>::internal_null_value_df4cf(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        );
    }
    DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<WasmNull>(FactoryBase::<Factory>::internal_wasm_null_b62c8(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
    ))
}

/// Read the address type from a Memory or Table descriptor.
pub unsafe fn GetAddressType(
    isolate: *mut Isolate,
    descriptor: DirectHandle<JSReceiver>,
    thrower: *mut ErrorThrower,
) -> __Cr_optional_15d95<u8> {
    let mut address_value = DirectHandle::<Object>::new();
    if !JSReceiver::GetProperty(isolate, descriptor, c"address".as_ptr())
        .internal_ToHandle_T_const_35_257d1(&raw mut address_value)
    {
        return __Cr_optional_15d95::<u8>::__Cr_new_nullopt_t_f03a1(nullopt);
    }
    if IsUndefined(address_value.internal_op_deref_const_1a7e3()) {
        return __Cr_optional_15d95::<u8>::__Cr_new_T_389_124fd(address_type::kI32);
    }
    let mut address = DirectHandle::<String_>::new();
    if !Object::ToString_Object_DirectHandle(isolate, address_value)
        .internal_ToHandle_T_const_282_87837(&raw mut address)
    {
        return __Cr_optional_15d95::<u8>::__Cr_new_nullopt_t_f03a1(nullopt);
    }
    if String_::IsEqualTo::<0>(
        address.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        basic_string_view::<i8, char_traits_i8> { __data_: c"i64".as_ptr(), __size_: 3, _of: std::marker::PhantomData },
    ) {
        return __Cr_optional_15d95::<u8>::__Cr_new_T_389_124fd(address_type::kI64);
    }
    if String_::IsEqualTo::<0>(
        address.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        basic_string_view::<i8, char_traits_i8> { __data_: c"i32".as_ptr(), __size_: 3, _of: std::marker::PhantomData },
    ) {
        return __Cr_optional_15d95::<u8>::__Cr_new_T_389_124fd(address_type::kI32);
    }
    ErrorThrower::TypeError(
        thrower,
        c"Unknown address type '%s'; pass 'i32' or 'i64'".as_ptr(),
        rt::va!(
            rt::scoped(String_::ToCString(
                address.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                std::ptr::null_mut::<usize>()
            ))
            .0
            .get()
        ),
    );
    __Cr_optional_15d95::<u8>::__Cr_new_nullopt_t_f03a1(nullopt)
}

/// new WebAssembly.Table(descriptor) -> WebAssembly.Table
pub unsafe fn Builtin_Impl_WebAssemblyTable(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    rt::local!(js_api_scope, WasmJSConstructorScope);
    WasmJSConstructorScope::ctor(js_api_scope, isolate, c"WebAssembly.Table()".as_ptr());
    let _js_api_scope = rt::guard(js_api_scope);
    let thrower = WasmJSConstructorScope::thrower(js_api_scope);
    if !CheckConstructCall(args, thrower, c"WebAssembly.Table".as_ptr()) {
        return WasmJSConstructorScope::AssertException(js_api_scope);
    }
    let mut descriptor = Handle::<JSReceiver>::new();
    if !TryCast_JSReceiver_Object_Handle(args.atOrUndefined(isolate, 1), &raw mut descriptor) {
        ErrorThrower::TypeError(thrower, c"Argument 0 must be a table descriptor".as_ptr(), rt::va!());
        return WasmJSConstructorScope::AssertException(js_api_scope);
    }
    // Parse the 'element' property of the `descriptor`.
    let mut value = DirectHandle::<Object>::new();
    if !JSReceiver::GetProperty(
        isolate,
        DirectHandle::<JSReceiver>::internal_new_T_674_f08ef(descriptor),
        c"element".as_ptr(),
    )
    .internal_ToHandle_T_const_35_257d1(&raw mut value)
    {
        return WasmJSConstructorScope::AssertException(js_api_scope);
    }
    let mut string = DirectHandle::<String_>::new();
    if !Object::ToString_Object_DirectHandle(isolate, value).internal_ToHandle_T_const_282_87837(&raw mut string) {
        return WasmJSConstructorScope::AssertException(js_api_scope);
    }
    let enabled_features = WasmEnabledFeatures::FromIsolate(isolate);
    // The JS api uses 'anyfunc' instead of 'funcref'.
    let type_: ValueType = if String_::IsEqualTo::<0>(
        string.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"anyfunc".as_ptr(),
            __size_: 7,
            _of: std::marker::PhantomData,
        },
    ) {
        kWasmFuncRef.base.to_ValueType()
    } else if String_::IsEqualTo::<0>(
        string.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"externref".as_ptr(),
            __size_: 9,
            _of: std::marker::PhantomData,
        },
    ) {
        kWasmExternRef.base.to_ValueType()
    } else if enabled_features.has_stringref()
        && String_::IsEqualTo::<0>(
            string.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"stringref".as_ptr(),
                __size_: 9,
                _of: std::marker::PhantomData,
            },
        )
    {
        kWasmStringRef.base.to_ValueType()
    } else if String_::IsEqualTo::<0>(
        string.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"anyref".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
    ) {
        kWasmAnyRef.base.to_ValueType()
    } else if String_::IsEqualTo::<0>(
        string.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"eqref".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
    ) {
        kWasmEqRef.base.to_ValueType()
    } else if String_::IsEqualTo::<0>(
        string.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"structref".as_ptr(),
            __size_: 9,
            _of: std::marker::PhantomData,
        },
    ) {
        kWasmStructRef.base.to_ValueType()
    } else if String_::IsEqualTo::<0>(
        string.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"arrayref".as_ptr(),
            __size_: 8,
            _of: std::marker::PhantomData,
        },
    ) {
        kWasmArrayRef.base.to_ValueType()
    } else if String_::IsEqualTo::<0>(
        string.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"i31ref".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
    ) {
        kWasmI31Ref.base.to_ValueType()
    } else {
        ErrorThrower::TypeError(
            thrower,
            c"Descriptor property 'element' must be a WebAssembly reference type".as_ptr(),
            rt::va!(),
        );
        return WasmJSConstructorScope::AssertException(js_api_scope);
    };
    // TODO(14616): Support shared types.
    // Parse the 'address' property of the `descriptor`.
    let mut maybe_address_type =
        GetAddressType(isolate, DirectHandle::<JSReceiver>::internal_new_T_674_f08ef(descriptor), thrower);
    if !maybe_address_type.__Cr_to_bool_const_b2e93() {
        return WasmJSConstructorScope::AssertException(js_api_scope);
    }
    let address_type = *__Cr_optional_15d95::<u8>::__Cr_op_deref_67575(&raw mut maybe_address_type);
    // Parse the 'initial' or 'minimum' property of the `descriptor`.
    let mut maybe_initial = GetInitialOrMinimumProperty(
        isolate,
        thrower,
        DirectHandle::<JSReceiver>::internal_new_T_674_f08ef(descriptor),
        address_type,
        max_table_init_entries() as usize,
    );
    if !maybe_initial.__Cr_to_bool_const_b2e93() {
        return WasmJSConstructorScope::AssertException(js_api_scope);
    }
    let initial = *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut maybe_initial) as u32;
    // Parse the 'maximum' property of the `descriptor`.
    let kNoMaximum = kMaxUInt64;
    let mut maybe_maybe_maximum = GetOptionalAddressValue(
        isolate,
        thrower,
        DirectHandle::<JSReceiver>::internal_new_T_674_f08ef(descriptor),
        c"maximum".as_ptr(),
        c"Property 'maximum'".as_ptr(),
        address_type,
        initial as isize,
        kNoMaximum,
    );
    if !__Cr_optional_15d95::<__Cr_optional_15d95<usize>>::__Cr_to_bool_const_7821f(&raw const maybe_maybe_maximum) {
        return WasmJSConstructorScope::AssertException(js_api_scope);
    }
    let maybe_maximum =
        *__Cr_optional_15d95::<__Cr_optional_15d95<usize>>::__Cr_op_deref_c7901(&raw mut maybe_maybe_maximum);
    let canonical_type = CanonicalValueType { base: type_.base };
    let mut initial_value = DirectHandle::<Object>::new();
    let element = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 2));
    if initial > 0 && args.length() >= 3 && !IsUndefined(element.internal_op_deref_const_1a7e3()) {
        let mut error_message = std::ptr::null::<i8>();
        if !JSToWasmObject(isolate, element, canonical_type, &raw mut error_message)
            .internal_ToHandle_T_const_282_87837(&raw mut initial_value)
        {
            ErrorThrower::TypeError(
                thrower,
                c"Argument 2 must be undefined or a value of type compatible with the type of the new table: %s."
                    .as_ptr(),
                rt::va!(error_message),
            );
            return WasmJSConstructorScope::AssertException(js_api_scope);
        }
    } else {
        initial_value = DirectHandle::<Object>::new_T_669::<HeapObject>(DefaultReferenceValue(isolate, type_));
        if initial > 0 && type_.base.is_abstract_ref() {
            match type_.base.generic_kind() {
                generic_kind::kString => {
                    ErrorThrower::TypeError(
                        thrower,
                        c"Missing initial value when creating stringref table".as_ptr(),
                        rt::va!(),
                    );
                    return WasmJSConstructorScope::AssertException(js_api_scope);
                }
                generic_kind::kStringViewWtf8 | generic_kind::kStringViewWtf16 | generic_kind::kStringViewIter => {
                    {
                        rt::temp!(t_1, string);
                        ErrorThrower::TypeError(
                            thrower,
                            c"%s has no JS representation".as_ptr(),
                            rt::va!(string::__Cr_c_str_const_e0295({
                                ValueTypeBase::name(t_1.p(), &raw const type_.base);
                                t_1.live()
                            })),
                        );
                    }
                    return WasmJSConstructorScope::AssertException(js_api_scope);
                }
                _ => {}
            }
        }
    }
    let mut map = DirectHandle::<Map>::new();
    if !GetDerivedMap(isolate, args).internal_ToHandle_T_const_282_87837(&raw mut map) {
        return WasmJSConstructorScope::AssertException(js_api_scope);
    }
    let mut dispatch_table = DirectHandle::<WasmDispatchTable>::new();
    // note: unused if previous param is false
    let table_obj = WasmTableObject::New(
        isolate,
        DirectHandle::<WasmTrustedInstanceData>::new(),
        type_,
        canonical_type,
        initial,
        maybe_maximum.base.base.base.base.base.__Cr_has_value_const_bef97(),
        __Cr_optional_15d95::<usize>::__Cr_value_or_i32_i32_ref_const_557_45101(&raw const maybe_maximum, &mut 0),
        initial_value,
        address_type,
        &raw mut dispatch_table,
        MaybeDirectHandle::<Map>::new_T_259::<Map>(map),
    );
    Tagged_Object::new_TaggedImpl_1_usize(table_obj.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    pub unsafe fn WebAssemblyTable(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // new WebAssembly.Table(descriptor) -> WebAssembly.Table
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_WebAssemblyTable(args, isolate).base.ptr()
    }
}

/// new WebAssembly.Memory(descriptor) -> WebAssembly.Memory
pub unsafe fn Builtin_Impl_WebAssemblyMemory(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    rt::local!(js_api_scope, WasmJSConstructorScope);
    WasmJSConstructorScope::ctor(js_api_scope, isolate, c"WebAssembly.Memory()".as_ptr());
    let _js_api_scope = rt::guard(js_api_scope);
    let thrower = WasmJSConstructorScope::thrower(js_api_scope);
    if !CheckConstructCall(args, thrower, c"WebAssembly.Memory".as_ptr()) {
        return WasmJSConstructorScope::AssertException(js_api_scope);
    }
    let mut descriptor = Handle::<JSReceiver>::new();
    if !TryCast_JSReceiver_Object_Handle(args.atOrUndefined(isolate, 1), &raw mut descriptor) {
        ErrorThrower::TypeError(thrower, c"Argument 0 must be a memory descriptor".as_ptr(), rt::va!());
        return WasmJSConstructorScope::AssertException(js_api_scope);
    }
    // Parse the 'address' property of the `descriptor`.
    let mut maybe_address_type =
        GetAddressType(isolate, DirectHandle::<JSReceiver>::internal_new_T_674_f08ef(descriptor), thrower);
    if !maybe_address_type.__Cr_to_bool_const_b2e93() {
        return WasmJSConstructorScope::AssertException(js_api_scope);
    }
    let address_type = *__Cr_optional_15d95::<u8>::__Cr_op_deref_67575(&raw mut maybe_address_type);
    let max_supported_pages: usize =
        if address_type == address_type::kI64 { kSpecMaxMemory64Pages } else { kSpecMaxMemory32Pages };
    // {max_supported_pages} will actually be in integer range. That's the type
    // {WasmMemoryObject::New} uses.
    // Parse the 'initial' or 'minimum' property of the `descriptor`.
    let mut maybe_initial = GetInitialOrMinimumProperty(
        isolate,
        thrower,
        DirectHandle::<JSReceiver>::internal_new_T_674_f08ef(descriptor),
        address_type,
        max_supported_pages,
    );
    if !maybe_initial.__Cr_to_bool_const_b2e93() {
        return WasmJSConstructorScope::AssertException(js_api_scope);
    }
    let initial = *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut maybe_initial);
    // Parse the 'maximum' property of the `descriptor`.
    let mut maybe_maybe_maximum = GetOptionalAddressValue(
        isolate,
        thrower,
        DirectHandle::<JSReceiver>::internal_new_T_674_f08ef(descriptor),
        c"maximum".as_ptr(),
        c"Property 'maximum'".as_ptr(),
        address_type,
        initial as isize,
        max_supported_pages,
    );
    if !__Cr_optional_15d95::<__Cr_optional_15d95<usize>>::__Cr_to_bool_const_7821f(&raw const maybe_maybe_maximum) {
        return WasmJSConstructorScope::AssertException(js_api_scope);
    }
    let mut maybe_maximum =
        *__Cr_optional_15d95::<__Cr_optional_15d95<usize>>::__Cr_op_deref_c7901(&raw mut maybe_maybe_maximum);
    // Parse the 'shared' property of the `descriptor`.
    let mut value = DirectHandle::<Object>::new();
    if !JSReceiver::GetProperty(
        isolate,
        DirectHandle::<JSReceiver>::internal_new_T_674_f08ef(descriptor),
        c"shared".as_ptr(),
    )
    .internal_ToHandle_T_const_35_257d1(&raw mut value)
    {
        return WasmJSConstructorScope::AssertException(js_api_scope);
    }
    let shared = StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(Object::BooleanValue::<Isolate>(
        value.internal_op_deref_const_1a7e3(),
        isolate,
    ));
    // Throw TypeError if shared is true, and the descriptor has no "maximum".
    if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&raw const shared)
        && !maybe_maximum.base.base.base.base.base.__Cr_has_value_const_bef97()
    {
        ErrorThrower::TypeError(thrower, c"If shared is true, maximum property should be defined.".as_ptr(), rt::va!());
        return WasmJSConstructorScope::AssertException(js_api_scope);
    }
    let mut map = DirectHandle::<Map>::new();
    if !GetDerivedMap(isolate, args).internal_ToHandle_T_const_282_87837(&raw mut map) {
        return WasmJSConstructorScope::AssertException(js_api_scope);
    }
    let mut memory_obj = DirectHandle::<WasmMemoryObject>::new();
    if !WasmMemoryObject::New(
        isolate,
        initial as i32,
        if maybe_maximum.__Cr_to_bool_const_b2e93() {
            *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut maybe_maximum) as i32
        } else {
            WasmMemoryObject::kNoMaximum
        },
        shared,
        address_type,
        MaybeDirectHandle::<Map>::new_T_259::<Map>(map),
    )
    .internal_ToHandle_T_const_282_87837(&raw mut memory_obj)
    {
        ErrorThrower::RangeError(thrower, c"could not allocate memory".as_ptr(), rt::va!());
        return WasmJSConstructorScope::AssertException(js_api_scope);
    }
    // The JSArrayBuffer will be allocated lazily later.
    Tagged_Object::new_TaggedImpl_1_usize(memory_obj.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    pub unsafe fn WebAssemblyMemory(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // new WebAssembly.Memory(descriptor) -> WebAssembly.Memory
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_WebAssemblyMemory(args, isolate).base.ptr()
    }
}

/// new WebAssembly.MemoryMapDescriptor(size) -> WebAssembly.MemoryMapDescriptor
pub unsafe fn WebAssemblyMemoryMapDescriptorImpl(info: *const FunctionCallbackInfo<Value>) {
    rt::check!((*v8_flags.p()).wasm_memory_control.to_bool(), V8_Fatal, c"v8_flags.wasm_memory_control");
    rt::local!(js_api_scope, WasmJSApiScope);
    WasmJSApiScope::ctor(js_api_scope, info, c"WebAssembly.MemoryMapDescriptor()".as_ptr());
    let _js_api_scope = rt::guard(js_api_scope);
    let mut parts = WasmJSApiScope::isolates_and_thrower(js_api_scope);
    let isolate = get_0_Isolate_ptr_f68e(&raw mut parts);
    let i_isolate = get_1_Isolate_ptr_48a1(&raw mut parts);
    let thrower = get_2_Isolate_ptr_b21c(&raw mut parts);
    if !FunctionCallbackInfo::<Value>::IsConstructCall(info) {
        ErrorThrower::TypeError(
            thrower,
            c"WebAssembly.MemoryMapDescriptor must be invoked with 'new'".as_ptr(),
            rt::va!(),
        );
        return;
    }
    let mut size = EnforceUint32(
        c"size".as_ptr(),
        Utils::OpenDirectHandle_Data_ptr(
            Local::<Value>::op_deref(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 0)) as *const Data,
            false,
        ),
        *i_isolate,
        thrower,
    );
    if !size.base.base.base.base.base.__Cr_has_value_const_bef97() {
        return;
    }
    let mut descriptor_obj = Local::<crate::include::v8_object::Object>::new();
    if !MaybeLocal::<crate::include::v8_object::Object>::v8_ToLocal_T_const_756_2b9e9(
        &WasmMemoryMapDescriptor::NewFromAnonymous(
            *isolate,
            *__Cr_optional_15d95::<u32>::__Cr_value_f7c19(&raw mut size) as usize,
            FunctionCallbackInfo::<Value>::This::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReceiverIndex },
            >(info),
        ),
        &raw mut descriptor_obj,
    ) {
        ErrorThrower::RuntimeError(thrower, c"Failed to create a MemoryMapDescriptor".as_ptr(), rt::va!());
        return;
    }
    ReturnValue::<Value>::Set_T::<crate::include::v8_object::Object>(
        &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
        >(info),
        descriptor_obj,
    );
}

/// Determines the type encoded in a value type property (e.g. type reflection).
/// Returns std::nullopt if there was an exception, or the decoded type upon
/// success (set to {wasm::kWasmVoid} in case the type could not be properly
/// recognized).
pub unsafe fn GetValueType(
    isolate: *mut Isolate,
    maybe: MaybeDirectHandle<Object>,
    enabled_features: WasmEnabledFeatures,
) -> __Cr_optional_15d95<ValueType> {
    let mut value = DirectHandle::<Object>::new();
    if !maybe.internal_ToHandle_T_const_282_87837(&raw mut value) {
        return __Cr_optional_15d95::<ValueType>::__Cr_new_nullopt_t_7c9c5(nullopt);
    }
    let mut string = DirectHandle::<String_>::new();
    if !Object::ToString_Object_DirectHandle(isolate, value).internal_ToHandle_T_const_282_87837(&raw mut string) {
        return __Cr_optional_15d95::<ValueType>::__Cr_new_nullopt_t_7c9c5(nullopt);
    }
    if String_::IsEqualTo::<0>(
        string.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        basic_string_view::<i8, char_traits_i8> { __data_: c"i32".as_ptr(), __size_: 3, _of: std::marker::PhantomData },
    ) {
        return __Cr_optional_15d95::<ValueType>::new_IndependentValueType_ref_0(kWasmI32);
    } else if String_::IsEqualTo::<0>(
        string.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        basic_string_view::<i8, char_traits_i8> { __data_: c"f32".as_ptr(), __size_: 3, _of: std::marker::PhantomData },
    ) {
        return __Cr_optional_15d95::<ValueType>::new_IndependentValueType_ref_0(kWasmF32);
    } else if String_::IsEqualTo::<0>(
        string.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        basic_string_view::<i8, char_traits_i8> { __data_: c"i64".as_ptr(), __size_: 3, _of: std::marker::PhantomData },
    ) {
        return __Cr_optional_15d95::<ValueType>::new_IndependentValueType_ref_0(kWasmI64);
    } else if String_::IsEqualTo::<0>(
        string.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        basic_string_view::<i8, char_traits_i8> { __data_: c"f64".as_ptr(), __size_: 3, _of: std::marker::PhantomData },
    ) {
        return __Cr_optional_15d95::<ValueType>::new_IndependentValueType_ref_0(kWasmF64);
    } else if String_::IsEqualTo::<0>(
        string.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"v128".as_ptr(),
            __size_: 4,
            _of: std::marker::PhantomData,
        },
    ) {
        return __Cr_optional_15d95::<ValueType>::new_IndependentValueType_ref_0(kWasmS128);
    } else if String_::IsEqualTo::<0>(
        string.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"externref".as_ptr(),
            __size_: 9,
            _of: std::marker::PhantomData,
        },
    ) {
        return __Cr_optional_15d95::<ValueType>::new_IndependentHeapType_ref_0(kWasmExternRef);
    } else if String_::IsEqualTo::<0>(
        string.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"anyfunc".as_ptr(),
            __size_: 7,
            _of: std::marker::PhantomData,
        },
    ) {
        // The JS api spec uses 'anyfunc' instead of 'funcref'.
        return __Cr_optional_15d95::<ValueType>::new_IndependentHeapType_ref_0(kWasmFuncRef);
    } else if String_::IsEqualTo::<0>(
        string.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"eqref".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
    ) {
        return __Cr_optional_15d95::<ValueType>::new_IndependentHeapType_ref_0(kWasmEqRef);
    } else if enabled_features.has_stringref()
        && String_::IsEqualTo::<0>(
            string.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"stringref".as_ptr(),
                __size_: 9,
                _of: std::marker::PhantomData,
            },
        )
    {
        return __Cr_optional_15d95::<ValueType>::new_IndependentHeapType_ref_0(kWasmStringRef);
    } else if String_::IsEqualTo::<0>(
        string.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"anyref".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
    ) {
        return __Cr_optional_15d95::<ValueType>::new_IndependentHeapType_ref_0(kWasmAnyRef);
    } else if String_::IsEqualTo::<0>(
        string.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"structref".as_ptr(),
            __size_: 9,
            _of: std::marker::PhantomData,
        },
    ) {
        return __Cr_optional_15d95::<ValueType>::new_IndependentHeapType_ref_0(kWasmStructRef);
    } else if String_::IsEqualTo::<0>(
        string.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"arrayref".as_ptr(),
            __size_: 8,
            _of: std::marker::PhantomData,
        },
    ) {
        return __Cr_optional_15d95::<ValueType>::new_IndependentHeapType_ref_0(kWasmArrayRef);
    } else if String_::IsEqualTo::<0>(
        string.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"i31ref".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
    ) {
        return __Cr_optional_15d95::<ValueType>::new_IndependentHeapType_ref_0(kWasmI31Ref);
    } else if String_::IsEqualTo::<0>(
        string.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"exnref".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
    ) {
        return __Cr_optional_15d95::<ValueType>::new_IndependentHeapType_ref_0(kWasmExnRef);
    }
    // Unrecognized type.
    __Cr_optional_15d95::<ValueType>::new_IndependentHeapType_ref_0(kWasmVoid)
}

pub unsafe fn ToI32(isolate: *mut Isolate, value: DirectHandle<Object>, i32_value: *mut i32) -> bool {
    if !IsUndefined(value.internal_op_deref_const_1a7e3()) {
        let mut int32_value = DirectHandle::<Object>::new();
        if !Object::ToInt32_Object_DirectHandle(isolate, value)
            .internal_ToHandle_T_const_282_02e1b::<Object>(&raw mut int32_value)
        {
            return false;
        }
        *i32_value = NumberToInt32(int32_value.internal_op_deref_const_1a7e3());
    }
    true
}

pub unsafe fn ToI64(isolate: *mut Isolate, value: DirectHandle<Object>, i64_value: *mut isize) -> bool {
    if !IsUndefined(value.internal_op_deref_const_1a7e3()) {
        let mut bigint_value = DirectHandle::<BigInt>::new();
        if !BigInt::FromObject_DirectHandle(isolate, value).internal_ToHandle_T_const_282_87837(&raw mut bigint_value) {
            return false;
        }
        *i64_value = BigInt::AsInt64(
            bigint_value.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            std::ptr::null_mut::<bool>(),
        );
    }
    true
}

pub unsafe fn ToF32(isolate: *mut Isolate, value: DirectHandle<Object>, f32_value: *mut f32) -> bool {
    if !IsUndefined(value.internal_op_deref_const_1a7e3()) {
        let mut number_value = DirectHandle_Number::new();
        if !Object::ToNumber_Object_DirectHandle(isolate, value)
            .internal_ToHandle_T_const_282_87837(&raw mut number_value)
        {
            return false;
        }
        *f32_value = DoubleToFloat32(Object::NumberValue_Tagged_Number(number_value.internal_op_deref_const_8c205()));
    }
    true
}

pub unsafe fn ToF64(isolate: *mut Isolate, value: DirectHandle<Object>, f64_value: *mut f64) -> bool {
    if !IsUndefined(value.internal_op_deref_const_1a7e3()) {
        let mut number_value = DirectHandle_Number::new();
        if !Object::ToNumber_Object_DirectHandle(isolate, value)
            .internal_ToHandle_T_const_282_87837(&raw mut number_value)
        {
            return false;
        }
        *f64_value = Object::NumberValue_Tagged_Number(number_value.internal_op_deref_const_8c205());
    }
    true
}

/// new WebAssembly.Global(descriptor[, value])
pub unsafe fn Builtin_Impl_WebAssemblyGlobal(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    rt::local!(js_api_scope, WasmJSConstructorScope);
    WasmJSConstructorScope::ctor(js_api_scope, isolate, c"WebAssembly.Global()".as_ptr());
    let _js_api_scope = rt::guard(js_api_scope);
    let thrower = WasmJSConstructorScope::thrower(js_api_scope);
    if !CheckConstructCall(args, thrower, c"WebAssembly.Global".as_ptr()) {
        return WasmJSConstructorScope::AssertException(js_api_scope);
    }
    let mut descriptor = Handle::<JSReceiver>::new();
    if !TryCast_JSReceiver_Object_Handle(args.atOrUndefined(isolate, 1), &raw mut descriptor) {
        ErrorThrower::TypeError(thrower, c"Argument 0 must be a global descriptor".as_ptr(), rt::va!());
        return WasmJSConstructorScope::AssertException(js_api_scope);
    }
    let enabled_features = WasmEnabledFeatures::FromIsolate(isolate);
    // The descriptor's 'mutable'.
    let mut value = DirectHandle::<Object>::new();
    if !JSReceiver::GetProperty(
        isolate,
        DirectHandle::<JSReceiver>::internal_new_T_674_f08ef(descriptor),
        c"mutable".as_ptr(),
    )
    .internal_ToHandle_T_const_35_257d1(&raw mut value)
    {
        return WasmJSConstructorScope::AssertException(js_api_scope);
    }
    let is_mutable = Object::BooleanValue::<Isolate>(value.internal_op_deref_const_1a7e3(), isolate);
    if is_mutable {
        Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kWasmMutableGlobals);
    }
    // The descriptor's type, called 'value'. It is called 'value' because this
    // descriptor is planned to be reused as the global's type for reflection,
    // so calling it 'type' is redundant.
    let maybe = MaybeDirectHandle::<Object>::internal_new_T_271_1b3f5(JSReceiver::GetProperty(
        isolate,
        DirectHandle::<JSReceiver>::internal_new_T_674_f08ef(descriptor),
        c"value".as_ptr(),
    ));
    let mut maybe_type = GetValueType(isolate, maybe, enabled_features);
    if !maybe_type.__Cr_to_bool_const_b2e93() {
        return WasmJSConstructorScope::AssertException(js_api_scope);
    }
    let type_ = *__Cr_optional_15d95::<ValueType>::__Cr_op_deref_67575(&raw mut maybe_type);
    if kWasmVoid.base.op_eq(type_) {
        ErrorThrower::TypeError(thrower, c"Descriptor property 'value' must be a WebAssembly type".as_ptr(), rt::va!());
        return WasmJSConstructorScope::AssertException(js_api_scope);
    }
    // Convert value to a WebAssembly value, the default value is 0.
    let value_arg = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 2));
    let mut i32_value: i32 = 0;
    let mut i64_value: isize = 0;
    let mut f32_value: f32 = 0.0;
    let mut f64_value: f64 = 0.0;
    let mut ref_value = DirectHandle::<Object>::new();
    let on_1 = type_.base.kind();
    match on_1 {
        kI32 => {
            if !ToI32(isolate, value_arg, &raw mut i32_value) {
                return WasmJSConstructorScope::AssertException(js_api_scope);
            }
        }
        kI64 => {
            if !ToI64(isolate, value_arg, &raw mut i64_value) {
                return WasmJSConstructorScope::AssertException(js_api_scope);
            }
        }
        kF32 => {
            if !ToF32(isolate, value_arg, &raw mut f32_value) {
                return WasmJSConstructorScope::AssertException(js_api_scope);
            }
        }
        kF64 => {
            if !ToF64(isolate, value_arg, &raw mut f64_value) {
                return WasmJSConstructorScope::AssertException(js_api_scope);
            }
        }
        kRef | kRefNull => {
            if on_1 == kRef {
                if args.length() < 3 {
                    ErrorThrower::TypeError(thrower, c"Non-defaultable global needs initial value".as_ptr(), rt::va!());
                    return WasmJSConstructorScope::AssertException(js_api_scope);
                }
            }
            // We need the wasm default value {null} over {undefined}.
            if args.length() < 3 {
                ref_value = DirectHandle::<Object>::new_T_669::<HeapObject>(DefaultReferenceValue(isolate, type_));
            } else {
                let mut error_message = std::ptr::null::<i8>();
                // While the JS API generally allows indexed types, it currently has
                // no way to specify such types in `new WebAssembly.Global(...)`.
                // TODO(14034): Fix this if that changes.
                let canonical_type = CanonicalValueType { base: type_.base };
                if !JSToWasmObject(isolate, value_arg, canonical_type, &raw mut error_message)
                    .internal_ToHandle_T_const_282_87837(&raw mut ref_value)
                {
                    ErrorThrower::TypeError(thrower, c"%s".as_ptr(), rt::va!(error_message));
                    return WasmJSConstructorScope::AssertException(js_api_scope);
                }
            }
        }
        kS128 => {
            ErrorThrower::TypeError(
                thrower,
                c"A global of type 'v128' cannot be created in JavaScript".as_ptr(),
                rt::va!(),
            );
            return WasmJSConstructorScope::AssertException(js_api_scope);
        }
        kI8 | kI16 | kF16 | kVoid | kTop | kBottom => {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        _ => {}
    }
    let mut map = DirectHandle::<Map>::new();
    if !GetDerivedMap(isolate, args).internal_ToHandle_T_const_282_87837(&raw mut map) {
        return WasmJSConstructorScope::AssertException(js_api_scope);
    }
    let offset: u32 = 0;
    let maybe_global_obj = WasmGlobalObject::New(
        isolate,
        DirectHandle::<WasmTrustedInstanceData>::new(),
        MaybeDirectHandle_Union_ByteArray_FixedArray::new(),
        type_,
        offset as i32,
        is_mutable,
        MaybeDirectHandle::<Map>::new_T_259::<Map>(map),
    );
    let mut global_obj = DirectHandle::<WasmGlobalObject>::new();
    if !maybe_global_obj.internal_ToHandle_T_const_282_87837(&raw mut global_obj) {
        return WasmJSConstructorScope::AssertException(js_api_scope);
    }
    match type_.base.kind() {
        kI32 => {
            WasmGlobalObject::SetI32(global_obj.op_arrow().internal_op_arrow_const_e867b().op_arrow(), i32_value);
        }
        kI64 => {
            WasmGlobalObject::SetI64(global_obj.op_arrow().internal_op_arrow_const_e867b().op_arrow(), i64_value);
        }
        kF32 => {
            WasmGlobalObject::SetF32(global_obj.op_arrow().internal_op_arrow_const_e867b().op_arrow(), f32_value);
        }
        kF64 => {
            WasmGlobalObject::SetF64(global_obj.op_arrow().internal_op_arrow_const_e867b().op_arrow(), f64_value);
        }
        kRef | kRefNull => {
            WasmGlobalObject::SetRef(global_obj.op_arrow().internal_op_arrow_const_e867b().op_arrow(), ref_value);
        }
        kS128 | kI8 | kI16 | kF16 | kVoid | kTop | kBottom => {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        _ => {}
    }
    Tagged_Object::new_TaggedImpl_1_usize(global_obj.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    pub unsafe fn WebAssemblyGlobal(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // new WebAssembly.Global(descriptor[, value])
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_WebAssemblyGlobal(args, isolate).base.ptr()
    }
}

pub unsafe fn GetIterableLength(isolate: *mut Isolate, iterable: DirectHandle<JSReceiver>) -> u32 {
    let mut property = DirectHandle::<Object>::new();
    if !JSReceiver::GetProperty_DirectHandle_Name(isolate, iterable, DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(FactoryBase::<Factory>::internal_length_string_e82f3(Isolate::factory(isolate) as *mut FactoryBase<Factory>))).internal_ToHandle_T_const_35_257d1(&raw mut property) {
        return kMaxUInt32;
    }
    let mut length: u32 = 0;
    if Object::ToArrayIndex(property.internal_op_deref_const_1a7e3(), &raw mut length) {
        return length;
    }
    if IsSmi_Tagged_Object(property.internal_op_deref_const_1a7e3()) {
        return kMaxUInt32;
    }
    let mut length_str = DirectHandle::<String_>::new();
    if !Object::ToString_Object_DirectHandle(isolate, property).internal_ToHandle_T_const_282_87837(&raw mut length_str)
    {
        return kMaxUInt32;
    }
    if !String_::AsArrayIndex(length_str.op_arrow().internal_op_arrow_const_e867b().op_arrow(), &raw mut length) {
        return kMaxUInt32;
    }
    length
}

/// WebAssembly.Tag
pub unsafe fn Builtin_Impl_WebAssemblyTag(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    rt::local!(js_api_scope, WasmJSConstructorScope);
    WasmJSConstructorScope::ctor(js_api_scope, isolate, c"WebAssembly.Tag()".as_ptr());
    let _js_api_scope = rt::guard(js_api_scope);
    let thrower = WasmJSConstructorScope::thrower(js_api_scope);
    if !CheckConstructCall(args, thrower, c"WebAssembly.Tag".as_ptr()) {
        return WasmJSConstructorScope::AssertException(js_api_scope);
    }
    let mut event_type = Handle::<JSReceiver>::new();
    if !TryCast_JSReceiver_Object_Handle(args.atOrUndefined(isolate, 1), &raw mut event_type) {
        ErrorThrower::TypeError(thrower, c"Argument 0 must be a tag type".as_ptr(), rt::va!());
        return WasmJSConstructorScope::AssertException(js_api_scope);
    }
    let enabled_features = WasmEnabledFeatures::FromIsolate(isolate);
    // Load the 'parameters' property of the event type.
    let mut parameters_value = DirectHandle::<Object>::new();
    if !JSReceiver::GetProperty(
        isolate,
        DirectHandle::<JSReceiver>::internal_new_T_674_f08ef(event_type),
        c"parameters".as_ptr(),
    )
    .internal_ToHandle_T_const_35_257d1(&raw mut parameters_value)
    {
        return WasmJSConstructorScope::AssertException(js_api_scope);
    }
    let mut parameters = DirectHandle::<JSReceiver>::new();
    if !TryCast_JSReceiver_Object_DirectHandle(parameters_value, &raw mut parameters) {
        ErrorThrower::TypeError(thrower, c"Argument 0 must be a tag type with 'parameters'".as_ptr(), rt::va!());
        return WasmJSConstructorScope::AssertException(js_api_scope);
    }
    let parameters_len = GetIterableLength(isolate, parameters);
    if parameters_len == kMaxUInt32 {
        ErrorThrower::TypeError(thrower, c"Argument 0 contains parameters without 'length'".as_ptr(), rt::va!());
        return WasmJSConstructorScope::AssertException(js_api_scope);
    }
    if parameters_len as usize > kV8MaxWasmFunctionParams {
        ErrorThrower::TypeError(thrower, c"Argument 0 contains too many parameters".as_ptr(), rt::va!());
        return WasmJSConstructorScope::AssertException(js_api_scope);
    }
    // Decode the tag type and construct a signature.
    rt::local!(param_types, vector_ValueType);
    vector_ValueType::__Cr_ctor_usize_T_653eb(param_types, parameters_len as usize, &kWasmVoid.base.to_ValueType());
    let _param_types = rt::guard(param_types);
    for i in 0..parameters_len {
        let type_ = vector_ValueType::op_index(param_types, i as usize);
        let maybe =
            MaybeDirectHandle::<Object>::internal_new_T_271_1b3f5(JSReceiver::GetElement(isolate, parameters, i));
        let mut maybe_type = GetValueType(isolate, maybe, enabled_features);
        if !maybe_type.__Cr_to_bool_const_b2e93() {
            return WasmJSConstructorScope::AssertException(js_api_scope);
        }
        *type_ = *__Cr_optional_15d95::<ValueType>::__Cr_op_deref_67575(&raw mut maybe_type);
        if kWasmVoid.base.op_eq(*type_) {
            ErrorThrower::TypeError(
                thrower,
                c"Argument 0 parameter type at index #%u must be a value type".as_ptr(),
                rt::va!(i),
            );
            return WasmJSConstructorScope::AssertException(js_api_scope);
        }
    }
    let sig = Signature::<ValueType>::new(0, parameters_len as usize, vector_ValueType::data(param_types));
    // Set the tag index to 0. It is only used for debugging purposes, and has no
    // meaningful value when declared outside of a wasm module.
    let tag = WasmExceptionTag::New(isolate, 0);
    let type_index =
        TypeCanonicalizer::AddRecursiveGroup(WasmEngine::type_canonicalizer(GetWasmEngine()), &raw const sig);
    let mut map = DirectHandle::<Map>::new();
    if !GetDerivedMap(isolate, args).internal_ToHandle_T_const_282_87837(&raw mut map) {
        return WasmJSConstructorScope::AssertException(js_api_scope);
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        WasmTagObject::New(
            isolate,
            &raw const sig,
            type_index,
            DirectHandle::<HeapObject>::new_T_669::<WasmExceptionTag>(tag),
            DirectHandle::<WasmTrustedInstanceData>::new(),
            MaybeDirectHandle::<Map>::new_T_259::<Map>(map),
        )
        .internal_op_deref_const_6bcd5()
        .base
        .base,
    )
}

impl CppBuiltin {
    pub unsafe fn WebAssemblyTag(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // WebAssembly.Tag
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_WebAssemblyTag(args, isolate).base.ptr()
    }
}

pub unsafe fn EncodeExceptionValues(
    isolate: *mut Isolate,
    signature: *const CanonicalSig,
    tag_object: DirectHandle<WasmTagObject>,
    arg: DirectHandle<Object>,
    thrower: *mut ErrorThrower,
    values_out: DirectHandle<crate::src::objects::fixed_array::FixedArray>,
) -> bool {
    let mut index: u32 = 0;
    let mut values = DirectHandle::<JSReceiver>::new();
    if !TryCast_JSReceiver_Object_DirectHandle(arg, &raw mut values) {
        ErrorThrower::TypeError(thrower, c"Exception values must be an iterable object".as_ptr(), rt::va!());
        return false;
    }
    let length = GetIterableLength(isolate, values);
    if length == kMaxUInt32 {
        ErrorThrower::TypeError(thrower, c"Exception values argument has no length".as_ptr(), rt::va!());
        return false;
    }
    if length as usize
        != Signature::<CanonicalValueType>::parameter_count(signature as *const Signature<CanonicalValueType>)
    {
        ErrorThrower::TypeError(
            thrower,
            c"Number of exception values does not match signature length".as_ptr(),
            rt::va!(),
        );
        return false;
    }
    let mut param_idx: usize = 0;
    while param_idx
        < Signature::<CanonicalValueType>::parameter_count(signature as *const Signature<CanonicalValueType>)
    {
        let mut value = DirectHandle::<Object>::new();
        if !JSReceiver::GetElement(isolate, values, param_idx as u32).internal_ToHandle_T_const_35_257d1(&raw mut value)
        {
            return false;
        }
        let type_ =
            Signature::<CanonicalValueType>::GetParam(signature as *const Signature<CanonicalValueType>, param_idx);
        match type_.base.kind() {
            kI32 => {
                let mut i32_: i32 = 0;
                if !ToI32(isolate, value, &raw mut i32_) {
                    return false;
                }
                EncodeI32ExceptionValue(values_out, &raw mut index, i32_ as u32);
            }
            kI64 => {
                let mut i64_: isize = 0;
                if !ToI64(isolate, value, &raw mut i64_) {
                    return false;
                }
                EncodeI64ExceptionValue(values_out, &raw mut index, i64_ as usize);
            }
            kF32 => {
                let mut f32_: f32 = 0.0;
                if !ToF32(isolate, value, &raw mut f32_) {
                    return false;
                }
                let mut i32_ = base_bit_cast_T_144_2b5b3::<f32, i32>(&raw const f32_);
                EncodeI32ExceptionValue(values_out, &raw mut index, i32_ as u32);
            }
            kF64 => {
                let mut f64_: f64 = 0.0;
                if !ToF64(isolate, value, &raw mut f64_) {
                    return false;
                }
                let mut i64_ = base_bit_cast_T_144_2b5b3::<f64, isize>(&raw const f64_);
                EncodeI64ExceptionValue(values_out, &raw mut index, i64_ as usize);
            }
            kRef | kRefNull => {
                let mut error_message = std::ptr::null::<i8>();
                if !JSToWasmObject(isolate, value, type_, &raw mut error_message)
                    .internal_ToHandle_T_const_282_87837(&raw mut value)
                {
                    ErrorThrower::TypeError(thrower, c"%s".as_ptr(), rt::va!(error_message));
                    return false;
                }
                TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                    values_out.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *mut TaggedArrayBase_FixedArray_Object,
                    {
                        let v_1 = index;
                        index = v_1.wrapping_add(1);
                        v_1
                    },
                    value.internal_op_deref_const_1a7e3(),
                    kDefaultMode,
                );
            }
            kS128 => {
                ErrorThrower::TypeError(thrower, c"Invalid type v128".as_ptr(), rt::va!());
                return false;
            }
            kI8 | kI16 | kF16 | kVoid | kTop | kBottom => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        param_idx = param_idx.wrapping_add(1);
    }
    true
}

/// WebAssembly.Exception
pub unsafe fn Builtin_Impl_WebAssemblyException(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    rt::local!(js_api_scope, WasmJSConstructorScope);
    WasmJSConstructorScope::ctor(js_api_scope, isolate, c"WebAssembly.Exception()".as_ptr());
    let _js_api_scope = rt::guard(js_api_scope);
    let thrower = WasmJSConstructorScope::thrower(js_api_scope);
    if !CheckConstructCall(args, thrower, c"WebAssembly.Exception".as_ptr()) {
        return WasmJSConstructorScope::AssertException(js_api_scope);
    }
    let arg0 = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1));
    if !IsWasmTagObject(arg0.internal_op_deref_const_1a7e3()) {
        ErrorThrower::TypeError(thrower, c"Argument 0 must be a WebAssembly tag".as_ptr(), rt::va!());
        return WasmJSConstructorScope::AssertException(js_api_scope);
    }
    let tag_object =
        internal_Cast_T_SourceLocation_520_cef79::<Object, WasmTagObject>(arg0, SourceLocation::CurrentIfDebug());
    let tag = DirectHandle::<WasmExceptionTag>::internal_new_T_Isolate_ptr_439a9(
        internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<WasmExceptionTag>(
            WasmTagObject::tag(tag_object.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    let js_tag = internal_Cast_T_SourceLocation_520_d1ea1::<JSObject, WasmTagObject>(
        crate::src::objects::contexts::Context::wasm_js_tag(Isolate::context(isolate).op_arrow()),
        SourceLocation::CurrentIfDebug(),
    );
    if tag.internal_op_deref_const_6bcd5().base.base.op_eq::<1>(WasmTagObject::tag(js_tag.op_arrow()).base) {
        ErrorThrower::TypeError(thrower, c"Argument 0 cannot be WebAssembly.JSTag".as_ptr(), rt::va!());
        return WasmJSConstructorScope::AssertException(js_api_scope);
    }
    let sig = TypeCanonicalizer::LookupFunctionSignature(
        GetTypeCanonicalizer(),
        CanonicalTypeIndex {
            base: TypeIndex {
                index: WasmTagObject::canonical_type_index(
                    tag_object.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                ) as u32,
            },
        },
    );
    if Signature::<CanonicalValueType>::return_count(sig as *const Signature<CanonicalValueType>) != 0 {
        ErrorThrower::TypeError(
            thrower,
            c"Invalid WebAssembly tag (return values not permitted in Exception tag)".as_ptr(),
            rt::va!(),
        );
        return WasmJSConstructorScope::AssertException(js_api_scope);
    }
    let size = WasmExceptionPackage::GetEncodedSize(sig);
    let values = DirectHandle::<crate::src::objects::fixed_array::FixedArray>::internal_new_T_674_f08ef(
        FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            size,
            allocation_type::kYoung,
            AllocationHint::new(),
        ),
    );
    let arg1 = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 2));
    if !EncodeExceptionValues(isolate, sig, tag_object, arg1, thrower, values) {
        return WasmJSConstructorScope::AssertException(js_api_scope);
    }
    // Third argument: optional ExceptionOption ({traceStack: <bool>}).
    let arg2 = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 3));
    if !IsNullOrUndefined(arg2.internal_op_deref_const_1a7e3()) && !IsJSReceiver(arg2.internal_op_deref_const_1a7e3()) {
        ErrorThrower::TypeError(thrower, c"Argument 2 is not an object".as_ptr(), rt::va!());
        return WasmJSConstructorScope::AssertException(js_api_scope);
    }
    let mut trace_stack = false;
    let mut trace_stack_obj = DirectHandle::<JSReceiver>::new();
    if TryCast_JSReceiver_Object_DirectHandle(arg2, &raw mut trace_stack_obj) {
        let mut trace_stack_value = DirectHandle::<Object>::new();
        if !JSReceiver::GetProperty(isolate, trace_stack_obj, c"traceStack".as_ptr())
            .internal_ToHandle_T_const_35_257d1(&raw mut trace_stack_value)
        {
            return WasmJSConstructorScope::AssertException(js_api_scope);
        }
        trace_stack = Object::BooleanValue::<Isolate>(trace_stack_value.internal_op_deref_const_1a7e3(), isolate);
    }
    let mut map = DirectHandle::<Map>::new();
    if !GetDerivedMap(isolate, args).internal_ToHandle_T_const_282_87837(&raw mut map) {
        return WasmJSConstructorScope::AssertException(js_api_scope);
    }
    let runtime_exception = WasmExceptionPackage::New_DirectHandle_FixedArray(
        isolate,
        tag,
        values,
        MaybeDirectHandle::<Map>::new_T_259::<Map>(map),
    );
    if trace_stack {
        // Skip frames up to and including `new.target` (to exclude the
        // WebAssembly.Exception constructor and any subclass constructors), or
        // just the top builtin frame if `new.target` is not a JSFunction (e.g. a
        // Proxy).
        let caller = Handle::<Object>::new_T_172::<HeapObject>(args.new_target());
        let mode: FrameSkipMode =
            if IsJSFunction(caller.internal_op_deref_const_2e33d()) { SKIP_UNTIL_SEEN } else { SKIP_FIRST };
        let mut capture_result = DirectHandle::<Object>::new();
        if !ErrorUtils::CaptureStackTrace(
            isolate,
            DirectHandle::<JSObject>::new_T_669::<WasmExceptionPackage>(runtime_exception),
            mode,
            caller,
        )
        .internal_ToHandle_T_const_35_257d1(&raw mut capture_result)
        {
            return WasmJSConstructorScope::AssertException(js_api_scope);
        }
    }
    Tagged_Object::new_TaggedImpl_1_usize(runtime_exception.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    pub unsafe fn WebAssemblyException(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // WebAssembly.Exception
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_WebAssemblyException(args, isolate).base.ptr()
    }
}

/// WebAssembly.promising(Function) -> Function
pub unsafe fn WebAssemblyPromising(info: *const FunctionCallbackInfo<Value>) {
    rt::local!(js_api_scope, WasmJSApiScope);
    WasmJSApiScope::ctor(js_api_scope, info, c"WebAssembly.promising()".as_ptr());
    let _js_api_scope = rt::guard(js_api_scope);
    let mut parts = WasmJSApiScope::isolate_and_thrower(js_api_scope);
    let isolate = __Cr_get_T_610_8d36b::<*mut Isolate, *mut ErrorThrower>(&raw mut parts);
    let thrower = __Cr_get_T_610_df36d::<Isolate, ErrorThrower>(&raw mut parts);
    Isolate::CountUsage(*isolate, crate::include::v8_isolate::Isolate::kWasmJavaScriptPromiseIntegration);
    let arg0 = Utils::OpenDirectHandle_Data_ptr(
        Local::<Value>::op_deref(&FunctionCallbackInfo::<Value>::op_index::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info, 0)) as *const Data,
        false,
    );
    if !IsCallable(arg0.internal_op_deref_const_1a7e3()) {
        ErrorThrower::TypeError(thrower, c"Argument 0 must be a function".as_ptr(), rt::va!());
        return;
    }
    let callable =
        internal_Cast_T_SourceLocation_520_cef79::<Object, JSReceiver>(arg0, SourceLocation::CurrentIfDebug());
    if !WasmExportedFunction::IsWasmExportedFunction(Tagged_Object::new_TaggedImpl_1_usize(
        callable.internal_op_deref_const_6bcd5().base.base,
    )) {
        ErrorThrower::TypeError(thrower, c"Argument 0 must be a WebAssembly exported function".as_ptr(), rt::va!());
        return;
    }
    let wasm_exported_function = internal_Cast_T_SourceLocation_520_d1ea1::<JSReceiver, WasmExportedFunction>(
        callable.internal_op_deref_const_6bcd5(),
        SourceLocation::CurrentIfDebug(),
    );
    let data = DirectHandle::<WasmExportedFunctionData>::internal_new_T_Isolate_ptr_439a9(
        SharedFunctionInfo::wasm_exported_function_data(
            JSFunction::shared(wasm_exported_function.op_arrow() as *const JSFunction).op_arrow(),
        ),
        *isolate,
    );
    let result = NewPromisingWasmFunction(*isolate, data);
    ReturnValue::<Value>::Set_T::<crate::include::v8_object::Object>(
        &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
        >(info),
        Utils::ToLocal_DirectHandle_JSObject(internal_Cast_T_SourceLocation_520_cef79::<JSFunction, JSObject>(
            result,
            SourceLocation::CurrentIfDebug(),
        )),
    );
}

/// WebAssembly.Suspending(Function) -> Suspending
pub unsafe fn Builtin_Impl_WebAssemblySuspending(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    rt::local!(js_api_scope, WasmJSConstructorScope);
    WasmJSConstructorScope::ctor(js_api_scope, isolate, c"WebAssembly.Suspending()".as_ptr());
    let _js_api_scope = rt::guard(js_api_scope);
    let thrower = WasmJSConstructorScope::thrower(js_api_scope);
    Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kWasmJavaScriptPromiseIntegration);
    if !CheckConstructCall(args, thrower, c"WebAssembly.Suspending".as_ptr()) {
        return WasmJSConstructorScope::AssertException(js_api_scope);
    }
    let arg0 = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1));
    if !IsCallable(arg0.internal_op_deref_const_1a7e3()) {
        ErrorThrower::TypeError(thrower, c"Argument 0 must be a function".as_ptr(), rt::va!());
        return WasmJSConstructorScope::AssertException(js_api_scope);
    }
    let callable =
        internal_Cast_T_SourceLocation_520_cef79::<Object, JSReceiver>(arg0, SourceLocation::CurrentIfDebug());
    if WasmExportedFunction::IsWasmExportedFunction(Tagged_Object::new_TaggedImpl_1_usize(
        callable.internal_op_deref_const_6bcd5().base.base,
    )) {
        ErrorThrower::TypeError(thrower, c"Argument 0 must not be a WebAssembly function".as_ptr(), rt::va!());
        return WasmJSConstructorScope::AssertException(js_api_scope);
    }
    let mut map = DirectHandle::<Map>::new();
    if !GetDerivedMap(isolate, args).internal_ToHandle_T_const_282_87837(&raw mut map) {
        return WasmJSConstructorScope::AssertException(js_api_scope);
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        WasmSuspendingObject::New(isolate, callable, MaybeDirectHandle::<Map>::new_T_259::<Map>(map))
            .internal_op_deref_const_6bcd5()
            .base
            .base,
    )
}

impl CppBuiltin {
    pub unsafe fn WebAssemblySuspending(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // WebAssembly.Suspending(Function) -> Suspending
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_WebAssemblySuspending(args, isolate).base.ptr()
    }
}

pub static kName_WasmGlobalObject: rt::Const<*const i8> = rt::Const::new(c"WebAssembly.Global".as_ptr());

pub static kName_WasmMemoryObject: rt::Const<*const i8> = rt::Const::new(c"WebAssembly.Memory".as_ptr());

pub static kName_WasmInstanceObject: rt::Const<*const i8> = rt::Const::new(c"WebAssembly.Instance".as_ptr());

pub static kName_WasmTableObject: rt::Const<*const i8> = rt::Const::new(c"WebAssembly.Table".as_ptr());

pub static kName_WasmExceptionPackage: rt::Const<*const i8> = rt::Const::new(c"WebAssembly.Exception".as_ptr());

pub unsafe fn WebAssemblyInstanceGetExportsImpl(info: *const FunctionCallbackInfo<Value>) {
    rt::local!(js_api_scope, WasmJSApiScope);
    WasmJSApiScope::ctor(js_api_scope, info, c"WebAssembly.Instance.exports()".as_ptr());
    let _js_api_scope = rt::guard(js_api_scope);
    let mut parts = WasmJSApiScope::isolate_and_thrower(js_api_scope);
    let isolate = __Cr_get_T_610_8d36b::<*mut Isolate, *mut ErrorThrower>(&raw mut parts);
    let thrower = __Cr_get_T_610_df36d::<Isolate, ErrorThrower>(&raw mut parts);
    let this_arg = DirectHandle::<Object>::new_T_669::<JSReceiver>(Utils::OpenDirectHandle_Object_ptr(
        Local::<crate::include::v8_object::Object>::op_deref(&FunctionCallbackInfo::<Value>::This::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReceiverIndex },
        >(info)),
        false,
    ));
    if !IsWasmInstanceObject(this_arg.internal_op_deref_const_1a7e3()) {
        ErrorThrower::TypeError(thrower, c"Receiver is not a %s".as_ptr(), rt::va!(*kName_WasmInstanceObject.p()));
        return;
    }
    let receiver = internal_Cast_T_SourceLocation_520_cef79::<Object, WasmInstanceObject>(
        this_arg,
        SourceLocation::CurrentIfDebug(),
    );
    let exports_object = DirectHandle::<JSObject>::internal_new_T_Isolate_ptr_439a9(
        internal_Cast_T_SourceLocation_520_d1ea1::<JSObject, JSObject>(
            WasmInstanceObject::exports_object(receiver.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            SourceLocation::CurrentIfDebug(),
        ),
        *isolate,
    );
    ReturnValue::<Value>::Set_T::<crate::include::v8_object::Object>(
        &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
        >(info),
        Utils::ToLocal_DirectHandle_JSObject(exports_object),
    );
}

pub unsafe fn WebAssemblyTableGetLengthImpl(info: *const FunctionCallbackInfo<Value>) {
    rt::local!(js_api_scope, WasmJSApiScope);
    WasmJSApiScope::ctor(js_api_scope, info, c"WebAssembly.Table.length()".as_ptr());
    let _js_api_scope = rt::guard(js_api_scope);
    let mut parts = WasmJSApiScope::isolate_and_thrower(js_api_scope);
    let isolate = __Cr_get_T_610_8d36b::<*mut Isolate, *mut ErrorThrower>(&raw mut parts);
    let thrower = __Cr_get_T_610_df36d::<Isolate, ErrorThrower>(&raw mut parts);
    let this_arg = DirectHandle::<Object>::new_T_669::<JSReceiver>(Utils::OpenDirectHandle_Object_ptr(
        Local::<crate::include::v8_object::Object>::op_deref(&FunctionCallbackInfo::<Value>::This::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReceiverIndex },
        >(info)),
        false,
    ));
    if !IsWasmTableObject(this_arg.internal_op_deref_const_1a7e3()) {
        ErrorThrower::TypeError(thrower, c"Receiver is not a %s".as_ptr(), rt::va!(*kName_WasmTableObject.p()));
        return;
    }
    let receiver =
        internal_Cast_T_SourceLocation_520_cef79::<Object, WasmTableObject>(this_arg, SourceLocation::CurrentIfDebug());
    let length = WasmTableObject::current_length(receiver.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    ReturnValue::<Value>::Set_T::<Value>(
        &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
        >(info),
        Utils::ToLocal_DirectHandle_Object(AddressValueFromUnsigned(
            *isolate,
            WasmTableObject::address_type(receiver.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            length as u32,
        )),
    );
}

/// WebAssembly.Table.grow(num, init_value = null) -> num
pub unsafe fn WebAssemblyTableGrowImpl(info: *const FunctionCallbackInfo<Value>) {
    rt::local!(js_api_scope, WasmJSApiScope);
    WasmJSApiScope::ctor(js_api_scope, info, c"WebAssembly.Table.grow()".as_ptr());
    let _js_api_scope = rt::guard(js_api_scope);
    let mut parts = WasmJSApiScope::isolate_and_thrower(js_api_scope);
    let isolate = __Cr_get_T_610_8d36b::<*mut Isolate, *mut ErrorThrower>(&raw mut parts);
    let thrower = __Cr_get_T_610_df36d::<Isolate, ErrorThrower>(&raw mut parts);
    let this_arg = DirectHandle::<Object>::new_T_669::<JSReceiver>(Utils::OpenDirectHandle_Object_ptr(
        Local::<crate::include::v8_object::Object>::op_deref(&FunctionCallbackInfo::<Value>::This::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReceiverIndex },
        >(info)),
        false,
    ));
    if !IsWasmTableObject(this_arg.internal_op_deref_const_1a7e3()) {
        ErrorThrower::TypeError(thrower, c"Receiver is not a %s".as_ptr(), rt::va!(*kName_WasmTableObject.p()));
        return;
    }
    let receiver =
        internal_Cast_T_SourceLocation_520_cef79::<Object, WasmTableObject>(this_arg, SourceLocation::CurrentIfDebug());
    let mut maybe_grow_by = AddressValueToU64(
        *isolate,
        thrower,
        Utils::OpenDirectHandle_Data_ptr(
            Local::<Value>::op_deref(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 0)) as *const Data,
            false,
        ),
        c"Argument 0".as_ptr(),
        WasmTableObject::address_type(receiver.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
    );
    if !maybe_grow_by.__Cr_to_bool_const_b2e93() {
        return;
    }
    let grow_by = *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut maybe_grow_by);
    let mut init_value: DirectHandle<Object>;
    if FunctionCallbackInfo::<Value>::Length(info) >= 2 {
        init_value = Utils::OpenDirectHandle_Data_ptr(
            Local::<Value>::op_deref(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 1)) as *const Data,
            false,
        );
        let mut error_message = std::ptr::null::<i8>();
        if !WasmTableObject::JSToWasmElement(*isolate, receiver, init_value, &raw mut error_message)
            .internal_ToHandle_T_const_282_87837(&raw mut init_value)
        {
            ErrorThrower::TypeError(thrower, c"Argument 1 is invalid: %s".as_ptr(), rt::va!(error_message));
            return;
        }
    } else if WasmTableObject::unsafe_type(receiver.op_arrow().internal_op_arrow_const_e867b().op_arrow())
        .base
        .is_non_nullable()
    {
        ErrorThrower::TypeError(
            thrower,
            c"Argument 1 must be specified for non-nullable element type".as_ptr(),
            rt::va!(),
        );
        return;
    } else {
        init_value = DirectHandle::<Object>::new_T_669::<HeapObject>(DefaultReferenceValue(
            *isolate,
            WasmTableObject::unsafe_type(receiver.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        ));
    }
    let dispatch_table = DirectHandle::<WasmDispatchTable>::internal_new_T_Isolate_ptr_439a9(
        WasmTableObject::trusted_dispatch_table(
            receiver.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            IsolateForSandbox::new_Isolate(*isolate),
        ),
        *isolate,
    );
    let old_size: i32 = if grow_by > max_table_size() as usize {
        -1
    } else {
        WasmTableObject::Grow(*isolate, receiver, dispatch_table, grow_by as u32, init_value)
    };
    if old_size < 0 {
        ErrorThrower::RangeError(thrower, c"failed to grow table by %lu".as_ptr(), rt::va!(grow_by));
        return;
    }
    ReturnValue::<Value>::Set_T::<Value>(
        &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
        >(info),
        Utils::ToLocal_DirectHandle_Object(AddressValueFromUnsigned(
            *isolate,
            WasmTableObject::address_type(receiver.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            old_size as u32,
        )),
    );
}

pub unsafe fn WasmObjectToJSReturnValue(
    return_value: *mut ReturnValue<Value>,
    value: DirectHandle<Object>,
    unsafe_type: ValueTypeBase,
    isolate: *mut Isolate,
    thrower: *mut ErrorThrower,
) -> bool {
    if unsafe_type.is_abstract_ref() {
        match unsafe_type.generic_kind() {
            generic_kind::kStringViewIter
            | generic_kind::kStringViewWtf8
            | generic_kind::kStringViewWtf16
            | generic_kind::kExn
            | generic_kind::kNoExn
            | generic_kind::kCont
            | generic_kind::kNoCont
            | generic_kind::kWaitqueue
            | generic_kind::kNoWaitqueue => {
                {
                    rt::temp!(t_1, string);
                    ErrorThrower::TypeError(
                        thrower,
                        c"invalid type %s".as_ptr(),
                        rt::va!(string::__Cr_c_str_const_e0295({
                            ValueTypeBase::name(t_1.p(), &raw const unsafe_type);
                            t_1.live()
                        })),
                    );
                }
                return false;
            }
            _ => {}
        }
    } else if unsafe_type.has_index() && unsafe_type.ref_type_kind() == ref_type_kind::kCont {
        {
            rt::temp!(t_2, string);
            ErrorThrower::TypeError(
                thrower,
                c"invalid type %s".as_ptr(),
                rt::va!(string::__Cr_c_str_const_e0295({
                    ValueTypeBase::name(t_2.p(), &raw const unsafe_type);
                    t_2.live()
                })),
            );
        }
        return false;
    }
    ReturnValue::<Value>::Set_T::<Value>(
        return_value,
        Utils::ToLocal_DirectHandle_Object(WasmToJSObject(isolate, value, kUnshareStrings)),
    );
    true
}

/// WebAssembly.Table.get(num) -> any
pub unsafe fn WebAssemblyTableGetImpl(info: *const FunctionCallbackInfo<Value>) {
    rt::local!(js_api_scope, WasmJSApiScope);
    WasmJSApiScope::ctor(js_api_scope, info, c"WebAssembly.Table.get()".as_ptr());
    let _js_api_scope = rt::guard(js_api_scope);
    let mut parts = WasmJSApiScope::isolate_and_thrower(js_api_scope);
    let isolate = __Cr_get_T_610_8d36b::<*mut Isolate, *mut ErrorThrower>(&raw mut parts);
    let thrower = __Cr_get_T_610_df36d::<Isolate, ErrorThrower>(&raw mut parts);
    let this_arg = DirectHandle::<Object>::new_T_669::<JSReceiver>(Utils::OpenDirectHandle_Object_ptr(
        Local::<crate::include::v8_object::Object>::op_deref(&FunctionCallbackInfo::<Value>::This::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReceiverIndex },
        >(info)),
        false,
    ));
    if !IsWasmTableObject(this_arg.internal_op_deref_const_1a7e3()) {
        ErrorThrower::TypeError(thrower, c"Receiver is not a %s".as_ptr(), rt::va!(*kName_WasmTableObject.p()));
        return;
    }
    let receiver =
        internal_Cast_T_SourceLocation_520_cef79::<Object, WasmTableObject>(this_arg, SourceLocation::CurrentIfDebug());
    let mut maybe_address = AddressValueToU64(
        *isolate,
        thrower,
        Utils::OpenDirectHandle_Data_ptr(
            Local::<Value>::op_deref(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 0)) as *const Data,
            false,
        ),
        c"Argument 0".as_ptr(),
        WasmTableObject::address_type(receiver.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
    );
    if !maybe_address.__Cr_to_bool_const_b2e93() {
        return;
    }
    let address = *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut maybe_address);
    if address > kMaxUInt32 as usize
        || !WasmTableObject::is_in_bounds(
            receiver.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            address as u32,
        )
    {
        {
            let mut t_2 = rt::room!(ValueType);
            rt::temp!(t_1, string);
            ErrorThrower::RangeError(
                thrower,
                c"invalid address %lu in %s table of size %d".as_ptr(),
                rt::va!(
                    address,
                    string::__Cr_c_str_const_e0295({
                        ValueTypeBase::name(t_1.p(), {
                            t_2 = WasmTableObject::unsafe_type(
                                receiver.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                            );
                            &raw const t_2.base
                        });
                        t_1.live()
                    }),
                    WasmTableObject::current_length(receiver.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                ),
            );
        }
        return;
    }
    let result = WasmTableObject::Get(*isolate, receiver, address as u32);
    let mut return_value = FunctionCallbackInfo::<Value>::GetReturnValue::<
        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
    >(info);
    if !WasmObjectToJSReturnValue(
        &raw mut return_value,
        result,
        WasmTableObject::unsafe_type(receiver.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base,
        *isolate,
        thrower,
    ) {}
}

/// WebAssembly.Table.set(num, any)
pub unsafe fn WebAssemblyTableSetImpl(info: *const FunctionCallbackInfo<Value>) {
    rt::local!(js_api_scope, WasmJSApiScope);
    WasmJSApiScope::ctor(js_api_scope, info, c"WebAssembly.Table.set()".as_ptr());
    let _js_api_scope = rt::guard(js_api_scope);
    let mut parts = WasmJSApiScope::isolate_and_thrower(js_api_scope);
    let isolate = __Cr_get_T_610_8d36b::<*mut Isolate, *mut ErrorThrower>(&raw mut parts);
    let thrower = __Cr_get_T_610_df36d::<Isolate, ErrorThrower>(&raw mut parts);
    let this_arg = DirectHandle::<Object>::new_T_669::<JSReceiver>(Utils::OpenDirectHandle_Object_ptr(
        Local::<crate::include::v8_object::Object>::op_deref(&FunctionCallbackInfo::<Value>::This::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReceiverIndex },
        >(info)),
        false,
    ));
    if !IsWasmTableObject(this_arg.internal_op_deref_const_1a7e3()) {
        ErrorThrower::TypeError(thrower, c"Receiver is not a %s".as_ptr(), rt::va!(*kName_WasmTableObject.p()));
        return;
    }
    let table_object =
        internal_Cast_T_SourceLocation_520_cef79::<Object, WasmTableObject>(this_arg, SourceLocation::CurrentIfDebug());
    let mut maybe_address = AddressValueToU64(
        *isolate,
        thrower,
        Utils::OpenDirectHandle_Data_ptr(
            Local::<Value>::op_deref(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 0)) as *const Data,
            false,
        ),
        c"Argument 0".as_ptr(),
        WasmTableObject::address_type(table_object.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
    );
    if !maybe_address.__Cr_to_bool_const_b2e93() {
        return;
    }
    let address = *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut maybe_address);
    if address > kMaxUInt32 as usize
        || !WasmTableObject::is_in_bounds(
            table_object.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            address as u32,
        )
    {
        {
            let mut t_2 = rt::room!(ValueType);
            rt::temp!(t_1, string);
            ErrorThrower::RangeError(
                thrower,
                c"invalid address %lu in %s table of size %d".as_ptr(),
                rt::va!(
                    address,
                    string::__Cr_c_str_const_e0295({
                        ValueTypeBase::name(t_1.p(), {
                            t_2 = WasmTableObject::unsafe_type(
                                table_object.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                            );
                            &raw const t_2.base
                        });
                        t_1.live()
                    }),
                    WasmTableObject::current_length(table_object.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                ),
            );
        }
        return;
    }
    let mut element: DirectHandle<Object>;
    if FunctionCallbackInfo::<Value>::Length(info) >= 2 {
        element = Utils::OpenDirectHandle_Data_ptr(
            Local::<Value>::op_deref(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 1)) as *const Data,
            false,
        );
        let mut error_message = std::ptr::null::<i8>();
        if !WasmTableObject::JSToWasmElement(*isolate, table_object, element, &raw mut error_message)
            .internal_ToHandle_T_const_282_87837(&raw mut element)
        {
            ErrorThrower::TypeError(thrower, c"Argument 1 is invalid for table: %s".as_ptr(), rt::va!(error_message));
            return;
        }
    } else if WasmTableObject::unsafe_type(table_object.op_arrow().internal_op_arrow_const_e867b().op_arrow())
        .base
        .is_defaultable()
    {
        element = DirectHandle::<Object>::new_T_669::<HeapObject>(DefaultReferenceValue(
            *isolate,
            WasmTableObject::unsafe_type(table_object.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        ));
    } else {
        {
            let mut t_4 = rt::room!(ValueType);
            rt::temp!(t_3, string);
            ErrorThrower::TypeError(
                thrower,
                c"Table of non-defaultable type %s needs explicit element".as_ptr(),
                rt::va!(string::__Cr_c_str_const_e0295({
                    ValueTypeBase::name(t_3.p(), {
                        t_4 = WasmTableObject::unsafe_type(
                            table_object.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                        );
                        &raw const t_4.base
                    });
                    t_3.live()
                })),
            );
        }
        return;
    }
    let dispatch_table = DirectHandle::<WasmDispatchTable>::internal_new_T_Isolate_ptr_439a9(
        WasmTableObject::trusted_dispatch_table(
            table_object.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            IsolateForSandbox::new_Isolate(*isolate),
        ),
        *isolate,
    );
    WasmTableObject::Set(*isolate, table_object, dispatch_table, address as u32, element);
}

/// WebAssembly.MemoryMapDescriptor.map()
pub unsafe fn WebAssemblyMemoryMapDescriptorMapImpl(info: *const FunctionCallbackInfo<Value>) {
    rt::check!((*v8_flags.p()).wasm_memory_control.to_bool(), V8_Fatal, c"v8_flags.wasm_memory_control");
    rt::local!(js_api_scope, WasmJSApiScope);
    WasmJSApiScope::ctor(js_api_scope, info, c"WebAssembly.MemoryMapDescriptor.map()".as_ptr());
    let _js_api_scope = rt::guard(js_api_scope);
    let mut parts = WasmJSApiScope::isolates_and_thrower(js_api_scope);
    let isolate = get_0_Isolate_ptr_f68e(&raw mut parts);
    let i_isolate = get_1_Isolate_ptr_48a1(&raw mut parts);
    let thrower = get_2_Isolate_ptr_b21c(&raw mut parts);
    let descriptor = crate::include::v8_object::Object::Unwrap::<WasmMemoryMapDescriptor, 28418>(
        *isolate,
        &FunctionCallbackInfo::<Value>::This::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReceiverIndex },
        >(info),
    );
    if descriptor.is_null() {
        ErrorThrower::TypeError(
            thrower,
            c"Incompatible receiver, expected WebAssembly.MemoryMapDescriptor".as_ptr(),
            rt::va!(),
        );
        return;
    }
    let memory_param = Utils::OpenDirectHandle_Data_ptr(
        Local::<Value>::op_deref(&FunctionCallbackInfo::<Value>::op_index::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info, 0)) as *const Data,
        false,
    );
    if !IsWasmMemoryObject(memory_param.internal_op_deref_const_1a7e3()) {
        ErrorThrower::TypeError(thrower, c"Parameter is not a WebAssembly.Memory".as_ptr(), rt::va!());
        return;
    }
    let memory = internal_Cast_T_SourceLocation_520_cef79::<Object, WasmMemoryObject>(
        memory_param,
        SourceLocation::CurrentIfDebug(),
    );
    let mut offset = EnforceUint32(
        c"Argument 1".as_ptr(),
        Utils::OpenDirectHandle_Data_ptr(
            Local::<Value>::op_deref(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 1)) as *const Data,
            false,
        ),
        *i_isolate,
        thrower,
    );
    if !offset.base.base.base.base.base.__Cr_has_value_const_bef97() {
        return;
    }
    let mapped_size = WasmMemoryMapDescriptor::Map(
        descriptor,
        *isolate,
        memory,
        *__Cr_optional_15d95::<u32>::__Cr_value_f7c19(&raw mut offset) as usize,
    );
    if mapped_size == 0 {
        ErrorThrower::RuntimeError(
            thrower,
            c"Failed to map the MemoryMapDescriptor to WebAssembly memory.".as_ptr(),
            rt::va!(),
        );
        return;
    }
    ReturnValue::<Value>::Set_isize(
        &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
        >(info),
        mapped_size as isize,
    );
}

/// WebAssembly.MemoryMapDescriptor.unmap()
pub unsafe fn WebAssemblyMemoryMapDescriptorUnmapImpl(info: *const FunctionCallbackInfo<Value>) {
    rt::check!((*v8_flags.p()).wasm_memory_control.to_bool(), V8_Fatal, c"v8_flags.wasm_memory_control");
    rt::local!(js_api_scope, WasmJSApiScope);
    WasmJSApiScope::ctor(js_api_scope, info, c"WebAssembly.MemoryMapDescriptor.unmap()".as_ptr());
    let _js_api_scope = rt::guard(js_api_scope);
    let mut parts = WasmJSApiScope::isolates_and_thrower(js_api_scope);
    let isolate = get_0_Isolate_ptr_f68e(&raw mut parts);
    let thrower = get_2_Isolate_ptr_b21c(&raw mut parts);
    let descriptor = crate::include::v8_object::Object::Unwrap::<WasmMemoryMapDescriptor, 28418>(
        *isolate,
        &FunctionCallbackInfo::<Value>::This::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReceiverIndex },
        >(info),
    );
    if descriptor.is_null() {
        ErrorThrower::TypeError(
            thrower,
            c"Incompatible receiver, expected WebAssembly.MemoryMapDescriptor".as_ptr(),
            rt::va!(),
        );
        return;
    }
    if !WasmMemoryMapDescriptor::Unmap(descriptor, *isolate) {
        ErrorThrower::RangeError(thrower, c"Failed to unmap the MemoryMapDescriptor.".as_ptr(), rt::va!());
    }
}

/// WebAssembly.Memory.grow(num) -> num
pub unsafe fn WebAssemblyMemoryGrowImpl(info: *const FunctionCallbackInfo<Value>) {
    rt::local!(js_api_scope, WasmJSApiScope);
    WasmJSApiScope::ctor(js_api_scope, info, c"WebAssembly.Memory.grow()".as_ptr());
    let _js_api_scope = rt::guard(js_api_scope);
    let mut parts = WasmJSApiScope::isolate_and_thrower(js_api_scope);
    let isolate = __Cr_get_T_610_8d36b::<*mut Isolate, *mut ErrorThrower>(&raw mut parts);
    let thrower = __Cr_get_T_610_df36d::<Isolate, ErrorThrower>(&raw mut parts);
    let this_arg = DirectHandle::<Object>::new_T_669::<JSReceiver>(Utils::OpenDirectHandle_Object_ptr(
        Local::<crate::include::v8_object::Object>::op_deref(&FunctionCallbackInfo::<Value>::This::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReceiverIndex },
        >(info)),
        false,
    ));
    if !IsWasmMemoryObject(this_arg.internal_op_deref_const_1a7e3()) {
        ErrorThrower::TypeError(thrower, c"Receiver is not a %s".as_ptr(), rt::va!(*kName_WasmMemoryObject.p()));
        return;
    }
    let receiver = internal_Cast_T_SourceLocation_520_cef79::<Object, WasmMemoryObject>(
        this_arg,
        SourceLocation::CurrentIfDebug(),
    );
    let mut maybe_delta_pages = AddressValueToU64(
        *isolate,
        thrower,
        Utils::OpenDirectHandle_Data_ptr(
            Local::<Value>::op_deref(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 0)) as *const Data,
            false,
        ),
        c"Argument 0".as_ptr(),
        WasmMemoryObject::address_type(receiver.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
    );
    if !maybe_delta_pages.__Cr_to_bool_const_b2e93() {
        return;
    }
    let delta_pages = *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut maybe_delta_pages);
    let mut backing_store =
        WasmMemoryObject::backing_store(receiver.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    let _backing_store = rt::guard(&raw mut backing_store);
    let old_pages = BackingStore::byte_length(
        CppGCManaged_Ptr::<BackingStore>::op_arrow(&raw mut backing_store),
        memory_order_seq_cst,
    ) / kWasmPageSize;
    let max_pages =
        WasmMemoryObject::maximum_pages(receiver.op_arrow().internal_op_arrow_const_e867b().op_arrow()) as usize;
    if delta_pages > max_pages.wrapping_sub(old_pages) {
        ErrorThrower::RangeError(thrower, c"Maximum memory size exceeded".as_ptr(), rt::va!());
        return;
    }
    let ret_: i32 = if delta_pages > kV8MaxWasmMemory64Pages.wrapping_sub(old_pages) {
        -1
    } else {
        WasmMemoryObject::Grow(*isolate, receiver, delta_pages as u32, grow_mode::kGrowBy)
    };
    if ret_ == -1 {
        ErrorThrower::RangeError(thrower, c"Unable to grow instance memory".as_ptr(), rt::va!());
        return;
    }
    ReturnValue::<Value>::Set_T::<Value>(
        &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
        >(info),
        Utils::ToLocal_DirectHandle_Object(AddressValueFromUnsigned(
            *isolate,
            WasmMemoryObject::address_type(receiver.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            ret_ as u32,
        )),
    );
}

/// WebAssembly.Memory.buffer -> ArrayBuffer
pub unsafe fn WebAssemblyMemoryGetBufferImpl(info: *const FunctionCallbackInfo<Value>) {
    rt::local!(js_api_scope, WasmJSApiScope);
    WasmJSApiScope::ctor(js_api_scope, info, c"WebAssembly.Memory.buffer".as_ptr());
    let _js_api_scope = rt::guard(js_api_scope);
    let mut parts = WasmJSApiScope::isolate_and_thrower(js_api_scope);
    let isolate = __Cr_get_T_610_8d36b::<*mut Isolate, *mut ErrorThrower>(&raw mut parts);
    let thrower = __Cr_get_T_610_df36d::<Isolate, ErrorThrower>(&raw mut parts);
    let this_arg = DirectHandle::<Object>::new_T_669::<JSReceiver>(Utils::OpenDirectHandle_Object_ptr(
        Local::<crate::include::v8_object::Object>::op_deref(&FunctionCallbackInfo::<Value>::This::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReceiverIndex },
        >(info)),
        false,
    ));
    if !IsWasmMemoryObject(this_arg.internal_op_deref_const_1a7e3()) {
        ErrorThrower::TypeError(thrower, c"Receiver is not a %s".as_ptr(), rt::va!(*kName_WasmMemoryObject.p()));
        return;
    }
    let receiver = internal_Cast_T_SourceLocation_520_cef79::<Object, WasmMemoryObject>(
        this_arg,
        SourceLocation::CurrentIfDebug(),
    );
    let buffer = WasmMemoryObject::GetArrayBuffer(*isolate, receiver);
    ReturnValue::<Value>::Set_T::<ArrayBufferBase>(
        &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
        >(info),
        Utils::ToLocal_DirectHandle_JSArrayBuffer(buffer),
    );
}

/// WebAssembly.Memory.toFixedLengthBuffer() -> ArrayBuffer
pub unsafe fn WebAssemblyMemoryToFixedLengthBufferImpl(info: *const FunctionCallbackInfo<Value>) {
    rt::local!(js_api_scope, WasmJSApiScope);
    WasmJSApiScope::ctor(js_api_scope, info, c"WebAssembly.Memory.toFixedLengthBuffer()".as_ptr());
    let _js_api_scope = rt::guard(js_api_scope);
    let mut parts = WasmJSApiScope::isolate_and_thrower(js_api_scope);
    let isolate = __Cr_get_T_610_8d36b::<*mut Isolate, *mut ErrorThrower>(&raw mut parts);
    let thrower = __Cr_get_T_610_df36d::<Isolate, ErrorThrower>(&raw mut parts);
    let this_arg = DirectHandle::<Object>::new_T_669::<JSReceiver>(Utils::OpenDirectHandle_Object_ptr(
        Local::<crate::include::v8_object::Object>::op_deref(&FunctionCallbackInfo::<Value>::This::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReceiverIndex },
        >(info)),
        false,
    ));
    if !IsWasmMemoryObject(this_arg.internal_op_deref_const_1a7e3()) {
        ErrorThrower::TypeError(thrower, c"Receiver is not a %s".as_ptr(), rt::va!(*kName_WasmMemoryObject.p()));
        return;
    }
    let receiver = internal_Cast_T_SourceLocation_520_cef79::<Object, WasmMemoryObject>(
        this_arg,
        SourceLocation::CurrentIfDebug(),
    );
    let buffer = WasmMemoryObject::ChangeArrayBufferResizability(
        *isolate,
        receiver,
        StrongAlias::<ResizableFlagTag, bool>::base_new_T_68e01(false),
    );
    ReturnValue::<Value>::Set_T::<ArrayBufferBase>(
        &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
        >(info),
        Utils::ToLocal_DirectHandle_JSArrayBuffer(buffer),
    );
}

/// WebAssembly.Memory.toResizableBuffer() -> ArrayBuffer
pub unsafe fn WebAssemblyMemoryToResizableBufferImpl(info: *const FunctionCallbackInfo<Value>) {
    rt::local!(js_api_scope, WasmJSApiScope);
    WasmJSApiScope::ctor(js_api_scope, info, c"WebAssembly.Memory.toResizableBuffer()".as_ptr());
    let _js_api_scope = rt::guard(js_api_scope);
    let mut parts = WasmJSApiScope::isolate_and_thrower(js_api_scope);
    let isolate = __Cr_get_T_610_8d36b::<*mut Isolate, *mut ErrorThrower>(&raw mut parts);
    let thrower = __Cr_get_T_610_df36d::<Isolate, ErrorThrower>(&raw mut parts);
    let this_arg = DirectHandle::<Object>::new_T_669::<JSReceiver>(Utils::OpenDirectHandle_Object_ptr(
        Local::<crate::include::v8_object::Object>::op_deref(&FunctionCallbackInfo::<Value>::This::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReceiverIndex },
        >(info)),
        false,
    ));
    if !IsWasmMemoryObject(this_arg.internal_op_deref_const_1a7e3()) {
        ErrorThrower::TypeError(thrower, c"Receiver is not a %s".as_ptr(), rt::va!(*kName_WasmMemoryObject.p()));
        return;
    }
    let receiver = internal_Cast_T_SourceLocation_520_cef79::<Object, WasmMemoryObject>(
        this_arg,
        SourceLocation::CurrentIfDebug(),
    );
    if !WasmMemoryObject::has_maximum_pages(receiver.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
        ErrorThrower::TypeError(thrower, c"Memory must have a maximum".as_ptr(), rt::va!());
        return;
    }
    let buffer = WasmMemoryObject::ChangeArrayBufferResizability(
        *isolate,
        receiver,
        StrongAlias::<ResizableFlagTag, bool>::base_new_T_68e01(true),
    );
    ReturnValue::<Value>::Set_T::<ArrayBufferBase>(
        &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
        >(info),
        Utils::ToLocal_DirectHandle_JSArrayBuffer(buffer),
    );
}

pub unsafe fn WebAssemblyExceptionGetArgImpl(info: *const FunctionCallbackInfo<Value>) {
    rt::local!(js_api_scope, WasmJSApiScope);
    WasmJSApiScope::ctor(js_api_scope, info, c"WebAssembly.Exception.getArg()".as_ptr());
    let _js_api_scope = rt::guard(js_api_scope);
    let mut parts = WasmJSApiScope::isolate_and_thrower(js_api_scope);
    let isolate = __Cr_get_T_610_8d36b::<*mut Isolate, *mut ErrorThrower>(&raw mut parts);
    let thrower = __Cr_get_T_610_df36d::<Isolate, ErrorThrower>(&raw mut parts);
    let this_arg = DirectHandle::<Object>::new_T_669::<JSReceiver>(Utils::OpenDirectHandle_Object_ptr(
        Local::<crate::include::v8_object::Object>::op_deref(&FunctionCallbackInfo::<Value>::This::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReceiverIndex },
        >(info)),
        false,
    ));
    if !IsWasmExceptionPackage(this_arg.internal_op_deref_const_1a7e3()) {
        ErrorThrower::TypeError(thrower, c"Receiver is not a %s".as_ptr(), rt::va!(*kName_WasmExceptionPackage.p()));
        return;
    }
    let exception = internal_Cast_T_SourceLocation_520_cef79::<Object, WasmExceptionPackage>(
        this_arg,
        SourceLocation::CurrentIfDebug(),
    );
    let mut tag_object = DirectHandle::<WasmTagObject>::new();
    if !GetFirstArgumentAsTag(info, thrower).internal_ToHandle_T_const_282_87837(&raw mut tag_object) {
        return;
    }
    let mut maybe_index = EnforceUint32(
        c"Index".as_ptr(),
        Utils::OpenDirectHandle_Data_ptr(
            Local::<Value>::op_deref(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 1)) as *const Data,
            false,
        ),
        *isolate,
        thrower,
    );
    if !maybe_index.__Cr_to_bool_const_b2e93() {
        return;
    }
    let index = *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut maybe_index);
    let maybe_values = WasmExceptionPackage::GetExceptionValues(*isolate, exception);
    let this_tag = WasmExceptionPackage::GetExceptionTag(*isolate, exception);
    if WasmTagObject::tag(tag_object.op_arrow().internal_op_arrow_const_e867b().op_arrow())
        .base
        .op_ne::<1>(this_tag.internal_op_deref_const_1a7e3().base)
    {
        ErrorThrower::TypeError(thrower, c"First argument does not match the exception tag".as_ptr(), rt::va!());
        return;
    }
    let sig = TypeCanonicalizer::LookupFunctionSignature(
        GetTypeCanonicalizer(),
        CanonicalTypeIndex {
            base: TypeIndex {
                index: WasmTagObject::canonical_type_index(
                    tag_object.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                ) as u32,
            },
        },
    );
    let values = internal_Cast_T_SourceLocation_520_cef79::<Object, crate::src::objects::fixed_array::FixedArray>(
        maybe_values,
        SourceLocation::CurrentIfDebug(),
    );
    if index >= Signature::<CanonicalValueType>::parameter_count(sig as *const Signature<CanonicalValueType>) as u32 {
        ErrorThrower::RangeError(thrower, c"Index out of range".as_ptr(), rt::va!());
        return;
    }
    // First, find the index in the values array.
    let mut decode_index: u32 = 0;
    // Since the bounds check above passed, the cast to int is safe.
    for i in 0..index as i32 {
        match Signature::<CanonicalValueType>::GetParam(sig as *const Signature<CanonicalValueType>, i as usize)
            .base
            .kind()
        {
            kI32 | kF32 => {
                decode_index = decode_index.wrapping_add(2);
            }
            kI64 | kF64 => {
                decode_index = decode_index.wrapping_add(4);
            }
            kRef | kRefNull => {
                decode_index = decode_index.wrapping_add(1);
            }
            kS128 => {
                decode_index = decode_index.wrapping_add(8);
            }
            kI8 | kI16 | kF16 | kVoid | kTop | kBottom => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
    }
    // Decode the value at {decode_index}.
    let mut return_value = FunctionCallbackInfo::<Value>::GetReturnValue::<
        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
    >(info);
    match Signature::<CanonicalValueType>::GetParam(sig as *const Signature<CanonicalValueType>, index as usize)
        .base
        .kind()
    {
        kI32 => {
            let mut u32_bits: u32 = 0;
            DecodeI32ExceptionValue(values, &raw mut decode_index, &raw mut u32_bits);
            ReturnValue::<Value>::Set_i32(&raw mut return_value, u32_bits as i32);
        }
        kI64 => {
            let mut u64_bits: usize = 0;
            DecodeI64ExceptionValue(values, &raw mut decode_index, &raw mut u64_bits);
            ReturnValue::<Value>::Set_T::<crate::include::v8_primitive::BigInt>(
                &raw mut return_value,
                Utils::ToLocal_Handle_BigInt(BigInt::FromInt64_Isolate(
                    *isolate,
                    u64_bits as isize,
                    allocation_type::kYoung,
                )),
            );
        }
        kF32 => {
            let mut f32_bits: u32 = 0;
            DecodeI32ExceptionValue(values, &raw mut decode_index, &raw mut f32_bits);
            ReturnValue::<Value>::Set(
                &raw mut return_value,
                base_bit_cast_T_144_2b5b3::<u32, f32>(&raw const f32_bits) as f64,
            );
        }
        kF64 => {
            let mut f64_bits: usize = 0;
            DecodeI64ExceptionValue(values, &raw mut decode_index, &raw mut f64_bits);
            ReturnValue::<Value>::Set(
                &raw mut return_value,
                base_bit_cast_T_144_2b5b3::<usize, f64>(&raw const f64_bits),
            );
        }
        kRef | kRefNull => {
            let obj = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
                TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                    values.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *const TaggedArrayBase_FixedArray_Object,
                    decode_index,
                ),
                *isolate,
            );
            if !WasmObjectToJSReturnValue(
                &raw mut return_value,
                obj,
                Signature::<CanonicalValueType>::GetParam(sig as *const Signature<CanonicalValueType>, index as usize)
                    .base,
                *isolate,
                thrower,
            ) {
                return;
            }
        }
        kS128 => {
            ErrorThrower::TypeError(thrower, c"Invalid type v128".as_ptr(), rt::va!());
        }
        kI8 | kI16 | kF16 | kVoid | kTop | kBottom => {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        _ => {}
    }
}

pub unsafe fn WebAssemblyExceptionIsImpl(info: *const FunctionCallbackInfo<Value>) {
    rt::local!(js_api_scope, WasmJSApiScope);
    WasmJSApiScope::ctor(js_api_scope, info, c"WebAssembly.Exception.is()".as_ptr());
    let _js_api_scope = rt::guard(js_api_scope);
    let mut parts = WasmJSApiScope::isolate_and_thrower(js_api_scope);
    let isolate = __Cr_get_T_610_8d36b::<*mut Isolate, *mut ErrorThrower>(&raw mut parts);
    let thrower = __Cr_get_T_610_df36d::<Isolate, ErrorThrower>(&raw mut parts);
    let this_arg = DirectHandle::<Object>::new_T_669::<JSReceiver>(Utils::OpenDirectHandle_Object_ptr(
        Local::<crate::include::v8_object::Object>::op_deref(&FunctionCallbackInfo::<Value>::This::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReceiverIndex },
        >(info)),
        false,
    ));
    if !IsWasmExceptionPackage(this_arg.internal_op_deref_const_1a7e3()) {
        ErrorThrower::TypeError(thrower, c"Receiver is not a %s".as_ptr(), rt::va!(*kName_WasmExceptionPackage.p()));
        return;
    }
    let exception = internal_Cast_T_SourceLocation_520_cef79::<Object, WasmExceptionPackage>(
        this_arg,
        SourceLocation::CurrentIfDebug(),
    );
    let tag = WasmExceptionPackage::GetExceptionTag(*isolate, exception);
    let mut tag_object = DirectHandle::<WasmTagObject>::new();
    if !GetFirstArgumentAsTag(info, thrower).internal_ToHandle_T_const_282_87837(&raw mut tag_object) {
        return;
    }
    ReturnValue::<Value>::Set_bool(
        &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
        >(info),
        WasmTagObject::tag(tag_object.op_arrow().internal_op_arrow_const_e867b().op_arrow())
            .base
            .op_eq::<1>(tag.internal_op_deref_const_1a7e3().base),
    );
}

pub unsafe fn WebAssemblyExceptionGetStackImpl(info: *const FunctionCallbackInfo<Value>) {
    rt::local!(js_api_scope, WasmJSApiScope);
    WasmJSApiScope::ctor(js_api_scope, info, c"WebAssembly.Exception.stack()".as_ptr());
    let _js_api_scope = rt::guard(js_api_scope);
    let thrower = WasmJSApiScope::thrower(js_api_scope);
    let this_arg = DirectHandle::<Object>::new_T_669::<JSReceiver>(Utils::OpenDirectHandle_Object_ptr(
        Local::<crate::include::v8_object::Object>::op_deref(&FunctionCallbackInfo::<Value>::This::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReceiverIndex },
        >(info)),
        false,
    ));
    if !IsWasmExceptionPackage(this_arg.internal_op_deref_const_1a7e3()) {
        ErrorThrower::TypeError(thrower, c"Receiver is not a %s".as_ptr(), rt::va!(*kName_WasmExceptionPackage.p()));
        return;
    }
    let exception = internal_Cast_T_SourceLocation_520_cef79::<Object, WasmExceptionPackage>(
        this_arg,
        SourceLocation::CurrentIfDebug(),
    );
    ReturnValue::<Value>::SetUndefined(&mut FunctionCallbackInfo::<Value>::GetReturnValue::<
        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
    >(info));
}

pub unsafe fn WebAssemblyGlobalGetValueCommon(js_api_scope: *mut WasmJSApiScope) {
    let mut parts = WasmJSApiScope::isolate_and_thrower(js_api_scope);
    let isolate = __Cr_get_T_610_8d36b::<*mut Isolate, *mut ErrorThrower>(&raw mut parts);
    let thrower = __Cr_get_T_610_df36d::<Isolate, ErrorThrower>(&raw mut parts);
    let info = WasmJSApiScope::callback_info(js_api_scope); // Needed by EXTRACT_THIS.
    let this_arg = DirectHandle::<Object>::new_T_669::<JSReceiver>(Utils::OpenDirectHandle_Object_ptr(
        Local::<crate::include::v8_object::Object>::op_deref(&FunctionCallbackInfo::<Value>::This::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReceiverIndex },
        >(info)),
        false,
    ));
    if !IsWasmGlobalObject(this_arg.internal_op_deref_const_1a7e3()) {
        ErrorThrower::TypeError(thrower, c"Receiver is not a %s".as_ptr(), rt::va!(*kName_WasmGlobalObject.p()));
        return;
    }
    let receiver = internal_Cast_T_SourceLocation_520_cef79::<Object, WasmGlobalObject>(
        this_arg,
        SourceLocation::CurrentIfDebug(),
    );
    let mut return_value = FunctionCallbackInfo::<Value>::GetReturnValue::<
        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
    >(info);
    let receiver_type = WasmGlobalObject::unsafe_type(receiver.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    match receiver_type.base.kind() {
        kI32 => {
            ReturnValue::<Value>::Set_i32(
                &raw mut return_value,
                WasmGlobalObject::GetI32(receiver.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            );
        }
        kI64 => {
            ReturnValue::<Value>::Set_T::<crate::include::v8_primitive::BigInt>(
                &raw mut return_value,
                Utils::ToLocal_Handle_BigInt(BigInt::FromInt64_Isolate(
                    *isolate,
                    WasmGlobalObject::GetI64(receiver.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    allocation_type::kYoung,
                )),
            );
        }
        kF32 => {
            ReturnValue::<Value>::Set(
                &raw mut return_value,
                WasmGlobalObject::GetF32(receiver.op_arrow().internal_op_arrow_const_e867b().op_arrow()) as f64,
            );
        }
        kF64 => {
            ReturnValue::<Value>::Set(
                &raw mut return_value,
                WasmGlobalObject::GetF64(receiver.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            );
        }
        kS128 => {
            ErrorThrower::TypeError(thrower, c"Can't get the value of s128 WebAssembly.Global".as_ptr(), rt::va!());
        }
        kRef | kRefNull => {
            if !WasmObjectToJSReturnValue(
                &raw mut return_value,
                WasmGlobalObject::GetRef(receiver.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                receiver_type.base,
                *isolate,
                thrower,
            ) {}
        }
        kI8 | kI16 | kF16 | kTop | kBottom | kVoid => {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        _ => {}
    }
}

/// WebAssembly.Global.valueOf() -> num
pub unsafe fn WebAssemblyGlobalValueOfImpl(info: *const FunctionCallbackInfo<Value>) {
    rt::local!(js_api_scope, WasmJSApiScope);
    WasmJSApiScope::ctor(js_api_scope, info, c"WebAssembly.Global.valueOf()".as_ptr());
    let _js_api_scope = rt::guard(js_api_scope);
    WebAssemblyGlobalGetValueCommon(js_api_scope);
}

/// get WebAssembly.Global.value -> num
pub unsafe fn WebAssemblyGlobalGetValueImpl(info: *const FunctionCallbackInfo<Value>) {
    rt::local!(js_api_scope, WasmJSApiScope);
    WasmJSApiScope::ctor(js_api_scope, info, c"get WebAssembly.Global.value)".as_ptr());
    let _js_api_scope = rt::guard(js_api_scope);
    WebAssemblyGlobalGetValueCommon(js_api_scope);
}

/// set WebAssembly.Global.value(num)
pub unsafe fn WebAssemblyGlobalSetValueImpl(info: *const FunctionCallbackInfo<Value>) {
    rt::local!(js_api_scope, WasmJSApiScope);
    WasmJSApiScope::ctor(js_api_scope, info, c"set WebAssembly.Global.value)".as_ptr());
    let _js_api_scope = rt::guard(js_api_scope);
    let mut parts = WasmJSApiScope::isolate_and_thrower(js_api_scope);
    let isolate = __Cr_get_T_610_8d36b::<*mut Isolate, *mut ErrorThrower>(&raw mut parts);
    let thrower = __Cr_get_T_610_df36d::<Isolate, ErrorThrower>(&raw mut parts);
    let this_arg = DirectHandle::<Object>::new_T_669::<JSReceiver>(Utils::OpenDirectHandle_Object_ptr(
        Local::<crate::include::v8_object::Object>::op_deref(&FunctionCallbackInfo::<Value>::This::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReceiverIndex },
        >(info)),
        false,
    ));
    if !IsWasmGlobalObject(this_arg.internal_op_deref_const_1a7e3()) {
        ErrorThrower::TypeError(thrower, c"Receiver is not a %s".as_ptr(), rt::va!(*kName_WasmGlobalObject.p()));
        return;
    }
    let receiver = internal_Cast_T_SourceLocation_520_cef79::<Object, WasmGlobalObject>(
        this_arg,
        SourceLocation::CurrentIfDebug(),
    );
    if WasmGlobalObject::is_mutable(receiver.op_arrow().internal_op_arrow_const_e867b().op_arrow()) == 0 {
        ErrorThrower::TypeError(thrower, c"Can't set the value of an immutable global.".as_ptr(), rt::va!());
        return;
    }
    let mut value = Utils::OpenDirectHandle_Data_ptr(
        Local::<Value>::op_deref(&FunctionCallbackInfo::<Value>::op_index::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info, 0)) as *const Data,
        false,
    );
    let unsafe_type = WasmGlobalObject::unsafe_type(receiver.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    match unsafe_type.base.kind() {
        kI32 => {
            let mut int32_value = DirectHandle::<Object>::new();
            if !Object::ToInt32_Object_DirectHandle(*isolate, value)
                .internal_ToHandle_T_const_282_02e1b::<Object>(&raw mut int32_value)
            {
                return;
            }
            WasmGlobalObject::SetI32(
                receiver.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                NumberToInt32(int32_value.internal_op_deref_const_1a7e3()),
            );
        }
        kI64 => {
            let mut bigint_value = DirectHandle::<BigInt>::new();
            if !BigInt::FromObject_DirectHandle(*isolate, value)
                .internal_ToHandle_T_const_282_87837(&raw mut bigint_value)
            {
                return;
            }
            WasmGlobalObject::SetI64(
                receiver.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                BigInt::AsInt64(
                    bigint_value.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    std::ptr::null_mut::<bool>(),
                ),
            );
        }
        kF32 => {
            let mut number_value = DirectHandle_Number::new();
            if !Object::ToNumber_Object_DirectHandle(*isolate, value)
                .internal_ToHandle_T_const_282_87837(&raw mut number_value)
            {
                return;
            }
            WasmGlobalObject::SetF32(
                receiver.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                DoubleToFloat32(Object::NumberValue_Tagged_Number(number_value.internal_op_deref_const_8c205())),
            );
        }
        kF64 => {
            let mut number_value = DirectHandle_Number::new();
            if !Object::ToNumber_Object_DirectHandle(*isolate, value)
                .internal_ToHandle_T_const_282_87837(&raw mut number_value)
            {
                return;
            }
            WasmGlobalObject::SetF64(
                receiver.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                Object::NumberValue_Tagged_Number(number_value.internal_op_deref_const_8c205()),
            );
        }
        kS128 => {
            ErrorThrower::TypeError(thrower, c"Can't set the value of s128 WebAssembly.Global".as_ptr(), rt::va!());
        }
        kRef | kRefNull => {
            let module: *const WasmModule =
                if WasmGlobalObject::has_trusted_data(receiver.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
                    WasmTrustedInstanceData::module(
                        WasmGlobalObject::trusted_data(
                            receiver.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                            IsolateForSandbox::new_Isolate(*isolate),
                        )
                        .op_arrow(),
                    )
                } else {
                    std::ptr::null::<WasmModule>()
                };
            let mut error_message = std::ptr::null::<i8>();
            if !JSToWasmObject_WasmModule_ptr(*isolate, module, value, unsafe_type, &raw mut error_message)
                .internal_ToHandle_T_const_282_87837(&raw mut value)
            {
                ErrorThrower::TypeError(thrower, c"%s".as_ptr(), rt::va!(error_message));
                return;
            }
            WasmGlobalObject::SetRef(receiver.op_arrow().internal_op_arrow_const_e867b().op_arrow(), value);
        }
        kI8 | kI16 | kF16 | kTop | kBottom | kVoid => {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        _ => {}
    }
}

pub unsafe fn WebAssemblyCompile(info: *const FunctionCallbackInfo<Value>) { WebAssemblyCompileImpl(info); }

pub unsafe fn WebAssemblyExceptionGetArg(info: *const FunctionCallbackInfo<Value>) {
    WebAssemblyExceptionGetArgImpl(info);
}

pub unsafe fn WebAssemblyExceptionGetStack(info: *const FunctionCallbackInfo<Value>) {
    WebAssemblyExceptionGetStackImpl(info);
}

pub unsafe fn WebAssemblyExceptionIs(info: *const FunctionCallbackInfo<Value>) { WebAssemblyExceptionIsImpl(info); }

pub unsafe fn WebAssemblyGlobalGetValue(info: *const FunctionCallbackInfo<Value>) {
    WebAssemblyGlobalGetValueImpl(info);
}

pub unsafe fn WebAssemblyGlobalSetValue(info: *const FunctionCallbackInfo<Value>) {
    WebAssemblyGlobalSetValueImpl(info);
}

pub unsafe fn WebAssemblyGlobalValueOf(info: *const FunctionCallbackInfo<Value>) { WebAssemblyGlobalValueOfImpl(info); }

pub unsafe fn WebAssemblyInstanceGetExports(info: *const FunctionCallbackInfo<Value>) {
    WebAssemblyInstanceGetExportsImpl(info);
}

pub unsafe fn WebAssemblyInstantiate(info: *const FunctionCallbackInfo<Value>) { WebAssemblyInstantiateImpl(info); }

pub unsafe fn WebAssemblyMemoryGetBuffer(info: *const FunctionCallbackInfo<Value>) {
    WebAssemblyMemoryGetBufferImpl(info);
}

pub unsafe fn WebAssemblyMemoryGrow(info: *const FunctionCallbackInfo<Value>) { WebAssemblyMemoryGrowImpl(info); }

pub unsafe fn WebAssemblyMemoryMapDescriptor(info: *const FunctionCallbackInfo<Value>) {
    WebAssemblyMemoryMapDescriptorImpl(info);
}

pub unsafe fn WebAssemblyMemoryMapDescriptorMap(info: *const FunctionCallbackInfo<Value>) {
    WebAssemblyMemoryMapDescriptorMapImpl(info);
}

pub unsafe fn WebAssemblyMemoryMapDescriptorUnmap(info: *const FunctionCallbackInfo<Value>) {
    WebAssemblyMemoryMapDescriptorUnmapImpl(info);
}

pub unsafe fn WebAssemblyMemoryToFixedLengthBuffer(info: *const FunctionCallbackInfo<Value>) {
    WebAssemblyMemoryToFixedLengthBufferImpl(info);
}

pub unsafe fn WebAssemblyMemoryToResizableBuffer(info: *const FunctionCallbackInfo<Value>) {
    WebAssemblyMemoryToResizableBufferImpl(info);
}

pub unsafe fn WebAssemblyModuleCustomSections(info: *const FunctionCallbackInfo<Value>) {
    WebAssemblyModuleCustomSectionsImpl(info);
}

pub unsafe fn WebAssemblyModuleExports(info: *const FunctionCallbackInfo<Value>) { WebAssemblyModuleExportsImpl(info); }

pub unsafe fn WebAssemblyModuleImports(info: *const FunctionCallbackInfo<Value>) { WebAssemblyModuleImportsImpl(info); }

pub unsafe fn WebAssemblyTableGet(info: *const FunctionCallbackInfo<Value>) { WebAssemblyTableGetImpl(info); }

pub unsafe fn WebAssemblyTableGetLength(info: *const FunctionCallbackInfo<Value>) {
    WebAssemblyTableGetLengthImpl(info);
}

pub unsafe fn WebAssemblyTableGrow(info: *const FunctionCallbackInfo<Value>) { WebAssemblyTableGrowImpl(info); }

pub unsafe fn WebAssemblyTableSet(info: *const FunctionCallbackInfo<Value>) { WebAssemblyTableSetImpl(info); }

pub unsafe fn WebAssemblyValidate(info: *const FunctionCallbackInfo<Value>) { WebAssemblyValidateImpl(info); }

/// TODO(titzer): we use the API to create the function template because the
/// internal guts are too ugly to replicate here.
pub unsafe fn NewFunctionTemplate(
    isolate: *mut Isolate,
    func: Option<unsafe fn(*const FunctionCallbackInfo<Value>)>,
    side_effect_type: SideEffectType,
) -> DirectHandle<FunctionTemplateInfo> {
    let v8_isolate = isolate as *mut crate::include::v8_isolate::Isolate;
    let templ = FunctionTemplate::New(
        v8_isolate,
        func,
        Local::<Data>::new(),
        Local::<crate::include::v8_template::Signature>::new(),
        0,
        constructor_behavior::kThrow,
        side_effect_type,
        std::ptr::null::<CFunction>(),
        0,
        0,
        0,
    );
    Utils::OpenDirectHandle_FunctionTemplate_ptr(Local::<FunctionTemplate>::op_deref(&raw const templ), false)
}

pub unsafe fn CreateFunc(
    isolate: *mut Isolate,
    name: DirectHandle<String_>,
    func: Option<unsafe fn(*const FunctionCallbackInfo<Value>)>,
    side_effect_type: SideEffectType,
) -> DirectHandle<JSFunction> {
    let temp = NewFunctionTemplate(isolate, func, side_effect_type);
    let function = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(
        ApiNatives::InstantiateFunction(isolate, temp, MaybeDirectHandle::<Name>::new_T_259::<String_>(name))
            .ToHandleChecked(),
    );
    function
}

pub unsafe fn InstallFunc(
    isolate: *mut Isolate,
    object: DirectHandle<JSObject>,
    str_: *const i8,
    func: Option<unsafe fn(*const FunctionCallbackInfo<Value>)>,
    length: i32,
    side_effect_type: SideEffectType,
) {
    let name = v8_str(isolate, str_);
    let function = CreateFunc(isolate, name, func, side_effect_type);
    SharedFunctionInfo::set_length(
        JSFunction::shared(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
        length as u16,
    );
    rt::check!(
        !JSObject::HasRealNamedProperty(isolate, object, DirectHandle::<Name>::new_T_669::<String_>(name))
            .FromMaybe(&true),
        V8_Fatal,
        c"!JSObject::HasRealNamedProperty(isolate, object, name).FromMaybe(true)"
    );
    rt::check!(
        Map::is_extensible(
            HeapObject::map(object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                .op_arrow()
        ),
        V8_Fatal,
        c"object->map()->is_extensible()"
    );
    JSObject::AddProperty_DirectHandle_Name(
        isolate,
        object,
        DirectHandle::<Name>::new_T_669::<String_>(name),
        DirectHandle::<Object>::new_T_669::<JSFunction>(function),
        NONE,
    );
}

pub unsafe fn CreateConstructorFunc(
    isolate: *mut Isolate,
    name: DirectHandle<String_>,
    builtin: Builtin,
    length: i32,
) -> DirectHandle<JSFunction> {
    let sfi = DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(Factory::NewSharedFunctionInfoForBuiltin(
        Isolate::factory(isolate),
        MaybeDirectHandle::<String_>::new_T_259::<String_>(name),
        builtin,
        length,
        kDontAdapt,
        function_kind::kNormalFunction,
    ));
    SharedFunctionInfo::set_language_mode(
        sfi.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        language_mode::kStrict,
    );
    SharedFunctionInfo::set_native(sfi.op_arrow().internal_op_arrow_const_e867b().op_arrow(), true);
    // WebIDL interface constructors have a read-only `prototype` property;
    // JSFunction::GetDerivedMap also relies on this when falling back to the
    // intrinsic default prototype.
    let function: DirectHandle<JSFunction> = {
        rt::local!(t_1, Factory_JSFunctionBuilder);
        Factory_JSFunctionBuilder::ctor(
            t_1,
            isolate,
            sfi,
            DirectHandle::<crate::src::objects::contexts::Context>::internal_new_T_674_84c5b::<NativeContext>(
                Isolate::native_context(isolate),
            ),
        );
        DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Factory_JSFunctionBuilder::Build(
            Factory_JSFunctionBuilder::set_map(
                t_1,
                DirectHandle::<Map>::internal_new_T_674_f08ef(Isolate::function_with_readonly_prototype_map(isolate)),
            ),
        ))
    };
    function
}

pub unsafe fn InstallConstructorFunc(
    isolate: *mut Isolate,
    object: DirectHandle<JSObject>,
    str_: *const i8,
    builtin: Builtin,
    length: i32,
) -> DirectHandle<JSFunction> {
    let name = v8_str(isolate, str_);
    let function = CreateConstructorFunc(isolate, name, builtin, length);
    rt::check!(
        !JSObject::HasRealNamedProperty(isolate, object, DirectHandle::<Name>::new_T_669::<String_>(name))
            .FromMaybe(&true),
        V8_Fatal,
        c"!JSObject::HasRealNamedProperty(isolate, object, name).FromMaybe(true)"
    );
    rt::check!(
        Map::is_extensible(
            HeapObject::map(object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                .op_arrow()
        ),
        V8_Fatal,
        c"object->map()->is_extensible()"
    );
    JSObject::AddProperty_DirectHandle_Name(
        isolate,
        object,
        DirectHandle::<Name>::new_T_669::<String_>(name),
        DirectHandle::<Object>::new_T_669::<JSFunction>(function),
        DONT_ENUM,
    );
    function
}

pub unsafe fn GetterName(isolate: *mut Isolate, name: DirectHandle<String_>) -> DirectHandle<String_> {
    Name::ToFunctionName_DirectHandle_String_(
        isolate,
        DirectHandle::<Name>::new_T_669::<String_>(name),
        DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_get_string_1626c(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        ),
    )
    .ToHandleChecked()
}

pub unsafe fn InstallGetter(
    isolate: *mut Isolate,
    object: DirectHandle<JSObject>,
    str_: *const i8,
    func: Option<unsafe fn(*const FunctionCallbackInfo<Value>)>,
) {
    let name = v8_str(isolate, str_);
    let function = CreateFunc(isolate, GetterName(isolate, name), func, side_effect_type::kHasNoSideEffect);
    JSObject::DefineOwnAccessorIgnoreAttributes_DirectHandle_JSObject(
        object,
        DirectHandle::<Name>::new_T_669::<String_>(name),
        DirectHandle::<Object>::new_T_669::<JSFunction>(function),
        DirectHandle::<Object>::internal_new_T_674_84c5b::<Null>(FactoryBase::<Factory>::internal_null_value_df4cf(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        NONE,
    )
    .Check();
}

pub unsafe fn SetterName(isolate: *mut Isolate, name: DirectHandle<String_>) -> DirectHandle<String_> {
    Name::ToFunctionName_DirectHandle_String_(
        isolate,
        DirectHandle::<Name>::new_T_669::<String_>(name),
        DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_set_string_62e8c(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        ),
    )
    .ToHandleChecked()
}

pub unsafe fn InstallGetterSetter(
    isolate: *mut Isolate,
    object: DirectHandle<JSObject>,
    str_: *const i8,
    getter: Option<unsafe fn(*const FunctionCallbackInfo<Value>)>,
    setter: Option<unsafe fn(*const FunctionCallbackInfo<Value>)>,
) {
    let name = v8_str(isolate, str_);
    let getter_func = CreateFunc(isolate, GetterName(isolate, name), getter, side_effect_type::kHasNoSideEffect);
    let setter_func = CreateFunc(isolate, SetterName(isolate, name), setter, side_effect_type::kHasSideEffect);
    SharedFunctionInfo::set_length(
        JSFunction::shared(setter_func.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
        1,
    );
    JSObject::DefineOwnAccessorIgnoreAttributes_DirectHandle_JSObject(
        object,
        DirectHandle::<Name>::new_T_669::<String_>(name),
        DirectHandle::<Object>::new_T_669::<JSFunction>(getter_func),
        DirectHandle::<Object>::new_T_669::<JSFunction>(setter_func),
        NONE,
    )
    .Check();
}

pub unsafe fn SetupConstructor(
    isolate: *mut Isolate,
    constructor: DirectHandle<JSFunction>,
    context_index: Context_Field,
    instance_type: InstanceType,
    instance_size: i32,
    name: *const i8,
    in_object_properties: i32,
) -> DirectHandle<JSObject> {
    // Needed by FastInitializeDerivedMap so subclass maps preserve in-object
    // fields (e.g. for WebAssembly.Exception).
    SharedFunctionInfo::set_expected_nof_properties(
        JSFunction::shared(constructor.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
        in_object_properties as u8,
    );
    JSFunction::EnsureHasInitialMap(isolate, constructor);
    let proto = DirectHandle::<JSObject>::internal_new_T_Isolate_ptr_439a9(
        internal_Cast_T_SourceLocation_520_d1ea1::<JSReceiver, JSObject>(
            JSFunction::instance_prototype(constructor.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    let map = Factory::NewContextfulMap(
        Isolate::factory(isolate),
        DirectHandle::<JSReceiver>::new_T_669::<JSFunction>(constructor),
        instance_type,
        instance_size,
        TERMINAL_FAST_ELEMENTS_KIND,
        in_object_properties,
        allocation_type::kMap,
    );
    JSFunction::SetInitialMap(isolate, constructor, map, DirectHandle_JSPrototype::new_T_669::<JSObject>(proto));
    let ro_attributes = DONT_ENUM | READ_ONLY;
    JSObject::AddProperty_DirectHandle_Name(
        isolate,
        proto,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<Symbol>(
            FactoryBase::<Factory>::internal_to_string_tag_symbol_4730a(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        DirectHandle::<Object>::new_T_669::<String_>(v8_str(isolate, name)),
        ro_attributes,
    );
    // Record the native context index on the constructor so
    // JSFunction::GetDerivedMap can look up the realm's intrinsic default
    // prototype when `new.target.prototype` is not a JSReceiver.
    JSObject::AddProperty_DirectHandle_Name(
        isolate,
        DirectHandle::<JSObject>::new_T_669::<JSFunction>(constructor),
        DirectHandle::<Name>::internal_new_T_674_84c5b::<Symbol>(
            FactoryBase::<Factory>::internal_native_context_index_symbol_23346(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        DirectHandle::<Object>::new_T_669::<Smi>(direct_handle_Smi(Smi::FromInt(context_index as i32), isolate)),
        ro_attributes,
    );
    crate::src::objects::contexts::Context::SetNoCell(
        Isolate::native_context(isolate).internal_op_arrow_const_e867b().op_arrow()
            as *mut crate::src::objects::contexts::Context,
        context_index as i32,
        Tagged_Object::new_TaggedImpl_1_usize(constructor.internal_op_deref_const_6bcd5().base.base),
        UPDATE_WRITE_BARRIER,
    );
    proto
}

pub static kWasmExceptionTagParams: rt::Const<[ValueType; 1]> =
    rt::Const::new([ValueType { base: ValueTypeBase { bit_field_: 6149 } }]);

pub static kWasmExceptionTagSignature: rt::Const<Signature<ValueType>> = rt::Const::new(Signature::<ValueType> {
    return_count_: 0,
    parameter_count_: 1,
    reps_: kWasmExceptionTagParams.p() as *const ValueType,
});

impl WasmJs {
    pub unsafe fn PrepareForSnapshot(isolate: *mut Isolate) {
        let global = DirectHandle::<JSGlobalObject>::internal_new_T_674_f08ef(Isolate::global_object(isolate));
        let native_context = DirectHandle::<NativeContext>::internal_new_T_Isolate_ptr_439a9(
            JSGlobalObject::native_context(global.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        );
        rt::check!(
            IsUndefined(crate::src::objects::contexts::Context::GetNoCell(
                native_context.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *mut crate::src::objects::contexts::Context,
                crate::src::objects::contexts::Context::WASM_WEBASSEMBLY_OBJECT_INDEX as i32
            )),
            V8_Fatal,
            c"IsUndefined( native_context->GetNoCell(Context::WASM_WEBASSEMBLY_OBJECT_INDEX))"
        );
        rt::check!(
            IsUndefined(crate::src::objects::contexts::Context::GetNoCell(
                native_context.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *mut crate::src::objects::contexts::Context,
                crate::src::objects::contexts::Context::WASM_MODULE_CONSTRUCTOR_INDEX as i32
            )),
            V8_Fatal,
            c"IsUndefined( native_context->GetNoCell(Context::WASM_MODULE_CONSTRUCTOR_INDEX))"
        );
        let f = Isolate::factory(isolate);
        // Create the WebAssembly object.
        let WebAssembly_string = v8_str(isolate, c"WebAssembly".as_ptr());
        // Not supposed to be called, hence using the kIllegal builtin as code.
        let sfi =
            DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(Factory::NewSharedFunctionInfoForBuiltin(
                f,
                MaybeDirectHandle::<String_>::new_T_259::<String_>(WebAssembly_string),
                builtin::Illegal,
                0,
                kDontAdapt,
                function_kind::kNormalFunction,
            ));
        SharedFunctionInfo::set_language_mode(
            sfi.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            language_mode::kStrict,
        );
        let ctor: DirectHandle<JSFunction> = {
            rt::local!(t_1, Factory_JSFunctionBuilder);
            Factory_JSFunctionBuilder::ctor(
                t_1,
                isolate,
                sfi,
                DirectHandle::<crate::src::objects::contexts::Context>::new_T_669::<NativeContext>(native_context),
            );
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Factory_JSFunctionBuilder::Build(t_1))
        };
        JSFunction::SetPrototype(
            isolate,
            ctor,
            DirectHandle::<Object>::internal_new_T_674_84c5b::<JSObject>(Isolate::initial_object_prototype(isolate)),
        );
        let webassembly = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObject(
            f,
            ctor,
            allocation_type::kOld,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        crate::src::objects::contexts::Context::set_wasm_webassembly_object(
            native_context.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                as *mut crate::src::objects::contexts::Context,
            webassembly.internal_op_deref_const_6bcd5(),
        );
        JSObject::AddProperty_DirectHandle_Name(
            isolate,
            webassembly,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<Symbol>(
                FactoryBase::<Factory>::internal_to_string_tag_symbol_4730a(f as *mut FactoryBase<Factory>),
            ),
            DirectHandle::<Object>::new_T_669::<String_>(WebAssembly_string),
            WasmJs_PrepareForSnapshot_ro_attributes,
        );
        InstallFunc(
            isolate,
            webassembly,
            c"compile".as_ptr(),
            Some(WebAssemblyCompile),
            1,
            side_effect_type::kHasSideEffect,
        );
        InstallFunc(
            isolate,
            webassembly,
            c"validate".as_ptr(),
            Some(WebAssemblyValidate),
            1,
            side_effect_type::kHasSideEffect,
        );
        InstallFunc(
            isolate,
            webassembly,
            c"instantiate".as_ptr(),
            Some(WebAssemblyInstantiate),
            1,
            side_effect_type::kHasSideEffect,
        );
        // Create the Module object.
        Self::InstallModule(isolate, webassembly);
        // Create the Instance object.
        let instance_constructor =
            InstallConstructorFunc(isolate, webassembly, c"Instance".as_ptr(), builtin::WebAssemblyInstance, 1);
        let instance_proto = SetupConstructor(
            isolate,
            instance_constructor,
            crate::src::objects::contexts::Context::WASM_INSTANCE_CONSTRUCTOR_INDEX,
            instance_types::WASM_INSTANCE_OBJECT_TYPE,
            WasmInstanceObject::kHeaderSize,
            c"WebAssembly.Instance".as_ptr(),
            0,
        );
        InstallGetter(isolate, instance_proto, c"exports".as_ptr(), Some(WebAssemblyInstanceGetExports));
        // Create the Table object.
        let table_constructor =
            InstallConstructorFunc(isolate, webassembly, c"Table".as_ptr(), builtin::WebAssemblyTable, 1);
        let table_proto = SetupConstructor(
            isolate,
            table_constructor,
            crate::src::objects::contexts::Context::WASM_TABLE_CONSTRUCTOR_INDEX,
            instance_types::WASM_TABLE_OBJECT_TYPE,
            WasmTableObject::kHeaderSize,
            c"WebAssembly.Table".as_ptr(),
            0,
        );
        InstallGetter(isolate, table_proto, c"length".as_ptr(), Some(WebAssemblyTableGetLength));
        InstallFunc(
            isolate,
            table_proto,
            c"grow".as_ptr(),
            Some(WebAssemblyTableGrow),
            1,
            side_effect_type::kHasSideEffect,
        );
        InstallFunc(
            isolate,
            table_proto,
            c"set".as_ptr(),
            Some(WebAssemblyTableSet),
            1,
            side_effect_type::kHasSideEffect,
        );
        InstallFunc(
            isolate,
            table_proto,
            c"get".as_ptr(),
            Some(WebAssemblyTableGet),
            1,
            side_effect_type::kHasNoSideEffect,
        );
        // Create the Memory object.
        let memory_constructor =
            InstallConstructorFunc(isolate, webassembly, c"Memory".as_ptr(), builtin::WebAssemblyMemory, 1);
        let memory_proto = SetupConstructor(
            isolate,
            memory_constructor,
            crate::src::objects::contexts::Context::WASM_MEMORY_CONSTRUCTOR_INDEX,
            instance_types::WASM_MEMORY_OBJECT_TYPE,
            WasmMemoryObject::kHeaderSize,
            c"WebAssembly.Memory".as_ptr(),
            0,
        );
        InstallFunc(
            isolate,
            memory_proto,
            c"grow".as_ptr(),
            Some(WebAssemblyMemoryGrow),
            1,
            side_effect_type::kHasSideEffect,
        );
        InstallGetter(isolate, memory_proto, c"buffer".as_ptr(), Some(WebAssemblyMemoryGetBuffer));
        InstallFunc(
            isolate,
            memory_proto,
            c"toFixedLengthBuffer".as_ptr(),
            Some(WebAssemblyMemoryToFixedLengthBuffer),
            0,
            side_effect_type::kHasSideEffect,
        );
        InstallFunc(
            isolate,
            memory_proto,
            c"toResizableBuffer".as_ptr(),
            Some(WebAssemblyMemoryToResizableBuffer),
            0,
            side_effect_type::kHasSideEffect,
        );
        // Create the Global object.
        let global_constructor =
            InstallConstructorFunc(isolate, webassembly, c"Global".as_ptr(), builtin::WebAssemblyGlobal, 1);
        let global_proto = SetupConstructor(
            isolate,
            global_constructor,
            crate::src::objects::contexts::Context::WASM_GLOBAL_CONSTRUCTOR_INDEX,
            instance_types::WASM_GLOBAL_OBJECT_TYPE,
            WasmGlobalObject::kHeaderSize,
            c"WebAssembly.Global".as_ptr(),
            0,
        );
        InstallFunc(
            isolate,
            global_proto,
            c"valueOf".as_ptr(),
            Some(WebAssemblyGlobalValueOf),
            0,
            side_effect_type::kHasNoSideEffect,
        );
        InstallGetterSetter(
            isolate,
            global_proto,
            c"value".as_ptr(),
            Some(WebAssemblyGlobalGetValue),
            Some(WebAssemblyGlobalSetValue),
        );
        // Create the Exception object.
        let tag_constructor = InstallConstructorFunc(isolate, webassembly, c"Tag".as_ptr(), builtin::WebAssemblyTag, 1);
        SetupConstructor(
            isolate,
            tag_constructor,
            crate::src::objects::contexts::Context::WASM_TAG_CONSTRUCTOR_INDEX,
            instance_types::WASM_TAG_OBJECT_TYPE,
            WasmTagObject::kHeaderSize,
            c"WebAssembly.Tag".as_ptr(),
            0,
        );
        let js_tag = WasmExceptionTag::New(isolate, 0);
        // Note the canonical_type_index is reset in WasmJs::Install s.t.
        // type_canonicalizer bookkeeping remains valid.
        let js_tag_object = DirectHandle::<JSObject>::new_T_669::<WasmTagObject>(WasmTagObject::New(
            isolate,
            kWasmExceptionTagSignature.p(),
            WasmJs_PrepareForSnapshot_kInitialCanonicalTypeIndex,
            DirectHandle::<HeapObject>::new_T_669::<WasmExceptionTag>(js_tag),
            DirectHandle::<WasmTrustedInstanceData>::new(),
            MaybeDirectHandle::<Map>::new(),
        ));
        crate::src::objects::contexts::Context::set_wasm_js_tag(
            native_context.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                as *mut crate::src::objects::contexts::Context,
            js_tag_object.internal_op_deref_const_6bcd5(),
        );
        JSObject::AddProperty(
            isolate,
            webassembly,
            c"JSTag".as_ptr(),
            DirectHandle::<Object>::new_T_669::<JSObject>(js_tag_object),
            WasmJs_PrepareForSnapshot_ro_attributes,
        );
        // Set up the runtime exception constructor.
        let exception_constructor =
            InstallConstructorFunc(isolate, webassembly, c"Exception".as_ptr(), builtin::WebAssemblyException, 2);
        let exception_proto = SetupConstructor(
            isolate,
            exception_constructor,
            crate::src::objects::contexts::Context::WASM_EXCEPTION_CONSTRUCTOR_INDEX,
            instance_types::WASM_EXCEPTION_PACKAGE_TYPE,
            WasmExceptionPackage::kSize,
            c"WebAssembly.Exception".as_ptr(),
            WasmExceptionPackage::kInObjectFieldCount as i32,
        );
        InstallFunc(
            isolate,
            exception_proto,
            c"getArg".as_ptr(),
            Some(WebAssemblyExceptionGetArg),
            2,
            side_effect_type::kHasSideEffect,
        );
        InstallFunc(
            isolate,
            exception_proto,
            c"is".as_ptr(),
            Some(WebAssemblyExceptionIs),
            1,
            side_effect_type::kHasSideEffect,
        );
        InstallGetter(isolate, exception_proto, c"stack".as_ptr(), Some(WebAssemblyExceptionGetStack));
        let initial_map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
            JSFunction::initial_map(exception_constructor.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        );
        Map::EnsureDescriptorSlack(isolate, initial_map, 2);
        let mut d = Descriptor::DataField(
            isolate,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<Symbol>(
                FactoryBase::<Factory>::internal_wasm_exception_tag_symbol_08f39(f as *mut FactoryBase<Factory>),
            ),
            Map::GetInObjectPropertyOffset(
                initial_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                WasmExceptionPackage::kTagIndex as i32,
            ),
            DONT_ENUM,
            Representation::Tagged(),
            true,
        );
        Map::AppendDescriptor(initial_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(), isolate, &raw mut d);
        let mut d = Descriptor::DataField(
            isolate,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<Symbol>(
                FactoryBase::<Factory>::internal_wasm_exception_values_symbol_d2964(f as *mut FactoryBase<Factory>),
            ),
            Map::GetInObjectPropertyOffset(
                initial_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                WasmExceptionPackage::kValuesIndex as i32,
            ),
            DONT_ENUM,
            Representation::Tagged(),
            true,
        );
        Map::AppendDescriptor(initial_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(), isolate, &raw mut d);
        // By default, make all exported functions an instance of {Function}.
        let function_map =
            DirectHandle::<Map>::internal_new_T_674_f08ef(Isolate::function_without_prototype_map(isolate));
        crate::src::objects::contexts::Context::set_wasm_exported_function_map(
            native_context.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                as *mut crate::src::objects::contexts::Context,
            function_map.internal_op_deref_const_6bcd5(),
        );
        // Setup errors.
        InstallError(
            isolate,
            webassembly,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_CompileError_string_b82aa(f as *mut FactoryBase<Factory>),
            ),
            crate::src::objects::contexts::Context::WASM_COMPILE_ERROR_FUNCTION_INDEX as i32,
            builtin::ErrorConstructor,
            1,
        );
        InstallError(
            isolate,
            webassembly,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_LinkError_string_fbf32(f as *mut FactoryBase<Factory>),
            ),
            crate::src::objects::contexts::Context::WASM_LINK_ERROR_FUNCTION_INDEX as i32,
            builtin::ErrorConstructor,
            1,
        );
        InstallError(
            isolate,
            webassembly,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_RuntimeError_string_82075(f as *mut FactoryBase<Factory>),
            ),
            crate::src::objects::contexts::Context::WASM_RUNTIME_ERROR_FUNCTION_INDEX as i32,
            builtin::ErrorConstructor,
            1,
        );
    }
}

pub const WasmJs_PrepareForSnapshot_ro_attributes: PropertyAttributes = DONT_ENUM | READ_ONLY;

/// Note the canonical_type_index is reset in WasmJs::Install s.t.
/// type_canonicalizer bookkeeping remains valid.
pub const WasmJs_PrepareForSnapshot_kInitialCanonicalTypeIndex: CanonicalTypeIndex =
    CanonicalTypeIndex { base: TypeIndex { index: 0 } };

impl WasmJs {
    pub unsafe fn InstallModule(isolate: *mut Isolate, webassembly: DirectHandle<JSObject>) {
        let global = DirectHandle::<JSGlobalObject>::internal_new_T_674_f08ef(Isolate::global_object(isolate));
        let native_context = DirectHandle::<NativeContext>::internal_new_T_Isolate_ptr_439a9(
            JSGlobalObject::native_context(global.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        );
        let module_constructor: DirectHandle<JSFunction>;
        if (*v8_flags.p()).js_source_phase_imports.to_bool() {
            // Check that this is a reinstallation of the Module object.
            let name = v8_str(isolate, c"Module".as_ptr());
            rt::check!(
                Maybe::<bool>::v8_ToChecked_const_dd023(&JSObject::HasRealNamedProperty(
                    isolate,
                    webassembly,
                    DirectHandle::<Name>::new_T_669::<String_>(name)
                )),
                V8_Fatal,
                c"JSObject::HasRealNamedProperty(isolate, webassembly, name).ToChecked()"
            );
            // Reinstall the Module object with AbstractModuleSource as prototype.
            module_constructor = CreateConstructorFunc(isolate, name, builtin::WebAssemblyModule, 1);
            // WebAssembly.Module is a subclass of %AbstractModuleSource%, hence
            // Object.GetPrototypeOf(WebAssembly.Module) === %AbstractModuleSource%.
            JSObject::ForceSetPrototype(
                isolate,
                DirectHandle::<JSObject>::new_T_669::<JSFunction>(module_constructor),
                DirectHandle_JSPrototype::new_T_669::<JSFunction>(internal_direct_handle_T_Isolate_ptr_140_6c2a3::<
                    JSFunction,
                >(
                    crate::src::objects::contexts::Context::abstract_module_source_function(
                        native_context.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                            as *const crate::src::objects::contexts::Context,
                    ),
                    isolate,
                )),
            );
            JSObject::SetOwnPropertyIgnoreAttributes(
                webassembly,
                DirectHandle::<Name>::new_T_669::<String_>(name),
                DirectHandle::<Object>::new_T_669::<JSFunction>(module_constructor),
                DONT_ENUM,
            )
            .Assert();
        } else {
            module_constructor =
                InstallConstructorFunc(isolate, webassembly, c"Module".as_ptr(), builtin::WebAssemblyModule, 1);
        }
        let module_proto = SetupConstructor(
            isolate,
            module_constructor,
            crate::src::objects::contexts::Context::WASM_MODULE_CONSTRUCTOR_INDEX,
            instance_types::WASM_MODULE_OBJECT_TYPE,
            WasmModuleObject::kHeaderSize,
            c"WebAssembly.Module".as_ptr(),
            0,
        );
        if (*v8_flags.p()).js_source_phase_imports.to_bool() {
            // Object.getPrototypeOf(WebAssembly.Module.prototype) ===
            // %AbstractModuleSource.prototype%.
            JSObject::ForceSetPrototype(
                isolate,
                module_proto,
                DirectHandle_JSPrototype::new_T_669::<JSObject>(internal_direct_handle_T_Isolate_ptr_140_6c2a3::<
                    JSObject,
                >(
                    crate::src::objects::contexts::Context::abstract_module_source_prototype(
                        native_context.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                            as *const crate::src::objects::contexts::Context,
                    ),
                    isolate,
                )),
            );
        }
        InstallFunc(
            isolate,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(module_constructor),
            c"imports".as_ptr(),
            Some(WebAssemblyModuleImports),
            1,
            side_effect_type::kHasNoSideEffect,
        );
        InstallFunc(
            isolate,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(module_constructor),
            c"exports".as_ptr(),
            Some(WebAssemblyModuleExports),
            1,
            side_effect_type::kHasNoSideEffect,
        );
        InstallFunc(
            isolate,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(module_constructor),
            c"customSections".as_ptr(),
            Some(WebAssemblyModuleCustomSections),
            2,
            side_effect_type::kHasNoSideEffect,
        );
    }

    pub unsafe fn Install(isolate: *mut Isolate) {
        let global = DirectHandle::<JSGlobalObject>::internal_new_T_674_f08ef(Isolate::global_object(isolate));
        let native_context = DirectHandle::<NativeContext>::internal_new_T_Isolate_ptr_439a9(
            JSGlobalObject::native_context(global.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        );
        if crate::src::objects::contexts::Context::is_wasm_js_installed(
            native_context.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                as *const crate::src::objects::contexts::Context,
        )
        .base
        .op_ne::<1>(Smi::zero().base)
        {
            return;
        }
        crate::src::objects::contexts::Context::set_is_wasm_js_installed(
            native_context.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                as *mut crate::src::objects::contexts::Context,
            Smi::FromInt(1),
        );
        // We always use the WebAssembly object from the native context; as this code
        // is executed before any user code, this is expected to be the same as the
        // global "WebAssembly" property. But even later during execution we always
        // want to use this preallocated object instead of whatever user code
        // installed as "WebAssembly" property.
        let webassembly = DirectHandle::<JSObject>::internal_new_T_Isolate_ptr_439a9(
            crate::src::objects::contexts::Context::wasm_webassembly_object(
                native_context.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *const crate::src::objects::contexts::Context,
            ),
            isolate,
        );
        if (*v8_flags.p()).js_source_phase_imports.to_bool() {
            // Reinstall the Module object with the experimental interface.
            Self::InstallModule(isolate, webassembly);
        }
        // Expose the API on the global object if not in jitless mode (with more
        // subtleties).
        //
        // Even in interpreter-only mode, wasm currently still creates executable
        // memory at runtime. Unexpose wasm until this changes.
        // The correctness fuzzers are a special case: many of their test cases are
        // built by fetching a random property from the global object, and thus
        // the global object layout must not change between configs. That is why we
        // continue exposing wasm on correctness fuzzers even in jitless mode.
        // TODO(jgruber): Remove this once / if wasm can run without executable
        // memory.
        let expose_wasm = !(*v8_flags.p()).jitless.to_bool()
            || (*v8_flags.p()).correctness_fuzzer_suppressions.to_bool()
            || FlagValues::wasm_jitless.to_bool();
        if expose_wasm {
            let WebAssembly_string = v8_str(isolate, c"WebAssembly".as_ptr());
            JSObject::AddProperty_DirectHandle_Name(
                isolate,
                DirectHandle::<JSObject>::new_T_669::<JSGlobalObject>(global),
                DirectHandle::<Name>::new_T_669::<String_>(WebAssembly_string),
                DirectHandle::<Object>::new_T_669::<JSObject>(webassembly),
                DONT_ENUM,
            );
        }
        // Reset the JSTag's canonical_type_index based on this Isolate's
        // type_canonicalizer.
        let js_tag_object = DirectHandle::<WasmTagObject>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_T_SourceLocation_520_d1ea1::<JSObject, WasmTagObject>(
                crate::src::objects::contexts::Context::wasm_js_tag(
                    native_context.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *const crate::src::objects::contexts::Context,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        WasmTagObject::set_canonical_type_index(
            js_tag_object.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            TypeCanonicalizer::AddRecursiveGroup(
                WasmEngine::type_canonicalizer(GetWasmEngine()),
                kWasmExceptionTagSignature.p(),
            )
            .base
            .index as i32,
        );
        if (*v8_flags.p()).wasm_test_streaming.to_bool() {
            Isolate::set_wasm_streaming_callback(isolate, Some(WasmStreamingCallbackForTesting));
        }
        if !Isolate::wasm_streaming_callback(isolate).is_none() {
            InstallFunc(
                isolate,
                webassembly,
                c"compileStreaming".as_ptr(),
                Some(WebAssemblyCompileStreaming),
                1,
                side_effect_type::kHasSideEffect,
            );
            InstallFunc(
                isolate,
                webassembly,
                c"instantiateStreaming".as_ptr(),
                Some(WebAssemblyInstantiateStreaming),
                1,
                side_effect_type::kHasSideEffect,
            );
        }
        // The native_context is not set up completely yet. That's why we cannot use
        // {WasmEnabledFeatures::FromIsolate} and have to use
        // {WasmEnabledFeatures::FromFlags} instead.
        let enabled_features = WasmEnabledFeatures::FromFlags();
        if enabled_features.has_memory_control() {
            Self::InstallMemoryControl(isolate, native_context, webassembly);
        }
        // Initialize and install JSPI feature.
        // JSPI is not supported by Wasm interpreter.
        if !FlagValues::wasm_jitless.to_bool() {
            rt::check!(
                crate::src::objects::contexts::Context::is_wasm_jspi_installed(
                    native_context.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *const crate::src::objects::contexts::Context
                )
                .base
                .op_eq::<1>(Smi::zero().base),
                V8_Fatal,
                c"native_context->is_wasm_jspi_installed() == Smi::zero()"
            );
            Isolate::WasmInitJSPIFeature(isolate);
            Self::InstallJSPromiseIntegration(isolate, webassembly);
            crate::src::objects::contexts::Context::set_is_wasm_jspi_installed(
                native_context.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *mut crate::src::objects::contexts::Context,
                Smi::FromInt(1),
            );
        }
    }

    pub unsafe fn InstallConditionalFeatures(isolate: *mut Isolate, context: DirectHandle<NativeContext>) {
        let webassembly = DirectHandle::<JSObject>::internal_new_T_Isolate_ptr_439a9(
            crate::src::objects::contexts::Context::wasm_webassembly_object(
                context.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *const crate::src::objects::contexts::Context,
            ),
            isolate,
        );
        if !Map::is_extensible(
            HeapObject::map(webassembly.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                .op_arrow(),
        ) {
            return;
        }
        if Map::is_access_check_needed(
            HeapObject::map(webassembly.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                .op_arrow(),
        ) {
            return;
        }
        // If you need to install some optional features, follow the pattern:
        //
        // if (isolate->IsMyWasmFeatureEnabled(context)) {
        //   DirectHandle<String> feature = isolate->factory()->...;
        //   if (!JSObject::HasRealNamedProperty(isolate, webassembly, feature)
        //            .FromMaybe(true)) {
        //     InstallFeature(isolate, webassembly);
        //   }
        // }

        // Install JSPI-related features.
        if !FlagValues::wasm_jitless.to_bool() {
            if crate::src::objects::contexts::Context::is_wasm_jspi_installed(
                context.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *const crate::src::objects::contexts::Context,
            )
            .base
            .op_eq::<1>(Smi::zero().base)
            {
                Isolate::WasmInitJSPIFeature(isolate);
                if Self::InstallJSPromiseIntegration(isolate, webassembly) {
                    crate::src::objects::contexts::Context::set_is_wasm_jspi_installed(
                        context.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                            as *mut crate::src::objects::contexts::Context,
                        Smi::FromInt(1),
                    );
                }
            }
        }
    }

    /// static
    /// Return true if this call results in JSPI being installed.
    pub unsafe fn InstallJSPromiseIntegration(isolate: *mut Isolate, webassembly: DirectHandle<JSObject>) -> bool {
        let suspender_string = v8_str(isolate, c"Suspender".as_ptr());
        if JSObject::HasRealNamedProperty(
            isolate,
            webassembly,
            DirectHandle::<Name>::new_T_669::<String_>(suspender_string),
        )
        .FromMaybe(&true)
        {
            return false;
        }
        let suspending_string = v8_str(isolate, c"Suspending".as_ptr());
        if JSObject::HasRealNamedProperty(
            isolate,
            webassembly,
            DirectHandle::<Name>::new_T_669::<String_>(suspending_string),
        )
        .FromMaybe(&true)
        {
            return false;
        }
        let promising_string = v8_str(isolate, c"promising".as_ptr());
        if JSObject::HasRealNamedProperty(
            isolate,
            webassembly,
            DirectHandle::<Name>::new_T_669::<String_>(promising_string),
        )
        .FromMaybe(&true)
        {
            return false;
        }
        let suspend_error_string = v8_str(isolate, c"SuspendError".as_ptr());
        if JSObject::HasRealNamedProperty(
            isolate,
            webassembly,
            DirectHandle::<Name>::new_T_669::<String_>(suspend_error_string),
        )
        .FromMaybe(&true)
        {
            return false;
        }
        let suspending_constructor =
            InstallConstructorFunc(isolate, webassembly, c"Suspending".as_ptr(), builtin::WebAssemblySuspending, 1);
        SetupConstructor(
            isolate,
            suspending_constructor,
            crate::src::objects::contexts::Context::WASM_SUSPENDING_CONSTRUCTOR_INDEX,
            instance_types::WASM_SUSPENDING_OBJECT_TYPE,
            WasmSuspendingObject::kHeaderSize,
            c"WebAssembly.Suspending".as_ptr(),
            0,
        );
        InstallFunc(
            isolate,
            webassembly,
            c"promising".as_ptr(),
            Some(WebAssemblyPromising),
            1,
            side_effect_type::kHasSideEffect,
        );
        InstallError(
            isolate,
            webassembly,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_SuspendError_string_c823c(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            crate::src::objects::contexts::Context::WASM_SUSPEND_ERROR_FUNCTION_INDEX as i32,
            builtin::ErrorConstructor,
            1,
        );
        true
    }

    pub unsafe fn InstallMemoryControl(
        isolate: *mut Isolate,
        context: DirectHandle<NativeContext>,
        webassembly: DirectHandle<JSObject>,
    ) {
        let v8_isolate = isolate as *mut crate::include::v8_isolate::Isolate;
        let constructor_template = FunctionTemplate::New(
            v8_isolate,
            Some(WebAssemblyMemoryMapDescriptor),
            Local::<Data>::new(),
            Local::<crate::include::v8_template::Signature>::new(),
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        let templ =
            FunctionTemplate::InstanceTemplate(Local::<FunctionTemplate>::op_arrow(&raw const constructor_template));
        let signature = crate::include::v8_template::Signature::New(v8_isolate, constructor_template);
        Template::Set_Isolate_ptr(
            Local::<ObjectTemplate>::op_arrow(&raw const templ) as *mut Template,
            v8_isolate,
            c"map".as_ptr(),
            Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
                v8_isolate,
                Some(WebAssemblyMemoryMapDescriptorMap),
                Local::<Data>::new_T_373::<Value>(Local::<Value>::new()),
                signature,
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local::<ObjectTemplate>::op_arrow(&raw const templ) as *mut Template,
            v8_isolate,
            c"unmap".as_ptr(),
            Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
                v8_isolate,
                Some(WebAssemblyMemoryMapDescriptorUnmap),
                Local::<Data>::new_T_373::<Value>(Local::<Value>::new()),
                signature,
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        crate::src::objects::contexts::Context::set_wasm_memory_map_descriptor_template(
            context.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                as *mut crate::src::objects::contexts::Context,
            Utils::OpenDirectHandle_ObjectTemplate_ptr(Local::<ObjectTemplate>::op_deref(&raw const templ), false)
                .internal_op_deref_const_6bcd5(),
        );
        let constructor_info = Utils::OpenDirectHandle_FunctionTemplate_ptr(
            Local::<FunctionTemplate>::op_deref(&raw const constructor_template),
            false,
        );
        let name = v8_str(isolate, c"MemoryMapDescriptor".as_ptr());
        let constructor_handle = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(
            ApiNatives::InstantiateFunction(
                isolate,
                constructor_info,
                MaybeDirectHandle::<Name>::new_T_259::<String_>(name),
            )
            .ToHandleChecked(),
        );
        JSObject::AddProperty(
            isolate,
            webassembly,
            c"MemoryMapDescriptor".as_ptr(),
            DirectHandle::<Object>::new_T_669::<JSFunction>(constructor_handle),
            DONT_ENUM,
        );
        crate::src::objects::contexts::Context::set_wasm_memory_map_descriptor_constructor(
            context.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                as *mut crate::src::objects::contexts::Context,
            constructor_handle.internal_op_deref_const_6bcd5(),
        );
    }
}

pub unsafe fn CompileTimeImportsFromOptions(
    ret: *mut CompileTimeImports,
    options: *const WasmModuleObject_CompileOptions,
) {
    CompileTimeImports::ctor(ret);
    let _result = rt::guard(ret);
    if ((*options).builtins & WasmModuleObject_CompileOptions_Builtins::kJsString as i32) != 0 {
        CompileTimeImports::Add(ret, compile_time_import::kJsString);
    }
    if !(*options).imported_string_constants_module.is_null() {
        string::op_assign_i8_ptr(
            CompileTimeImports::constants_module(ret),
            (*options).imported_string_constants_module,
        );
        CompileTimeImports::Add(ret, compile_time_import::kStringConstants);
    }
    core::mem::forget(_result);
}

impl WasmJs {
    pub unsafe fn CompileTimeImportsFromArgument(
        ret: *mut CompileTimeImports,
        arg: DirectHandle<Object>,
        isolate: *mut Isolate,
        enabled_features: WasmEnabledFeatures,
    ) {
        rt::local!(result, CompileTimeImports);
        CompileTimeImports::ctor(result);
        let _result = rt::guard(result);
        if !IsJSReceiver(arg.internal_op_deref_const_1a7e3()) {
            CompileTimeImports::wasm_ctor_CompileTimeImports_ref_30145(ret, result);
            return;
        }
        let receiver =
            internal_Cast_T_SourceLocation_520_cef79::<Object, JSReceiver>(arg, SourceLocation::CurrentIfDebug());
        // ==================== Builtins ====================
        let mut builtins = DirectHandle::<JSAny>::new();
        if !internal_Cast_T_SourceLocation_520_bf315::<Object, JSAny>(
            JSReceiver::GetProperty(isolate, receiver, c"builtins".as_ptr()),
            SourceLocation::CurrentIfDebug(),
        )
        .internal_To_T_const_85_50569(&raw mut builtins)
        {
            CompileTimeImports::ctor(ret);
            return;
        }
        if IsJSReceiver(builtins.internal_op_deref_const_8c205().base) {
            let mut length_obj = DirectHandle::<Object>::new();
            if !Object::GetLengthFromArrayLike(
                isolate,
                internal_Cast_T_SourceLocation_520_cef79::<JSAny, JSReceiver>(
                    builtins,
                    SourceLocation::CurrentIfDebug(),
                ),
            )
            .internal_To_T_const_289_0bbc7(&raw mut length_obj)
            {
                CompileTimeImports::ctor(ret);
                return;
            }
            let raw_length = Object::NumberValue_Tagged_Object(length_obj.internal_op_deref_const_1a7e3());
            // Technically we should probably iterate up to 2^53-1 if {length_obj} says
            // so, but lengths above 2^32 probably don't happen in practice (and would
            // be very slow if they do), so just use a saturating to-uint32 conversion
            // for simplicity.
            let len: u32 = if raw_length >= kMaxUInt32 as f64 { kMaxUInt32 } else { rt::f64_to_u32(raw_length) };
            for i in 0..len {
                rt::local!(it, LookupIterator);
                LookupIterator::ctor(it, isolate, builtins, i as usize, LookupIterator::DEFAULT);
                let maybe_found = JSReceiver::HasProperty(it);
                if maybe_found.v8_IsEmpty_const_ccf13() {
                    CompileTimeImports::ctor(ret);
                    return;
                }
                if !Maybe::<bool>::v8_FromJust_const_fc48b(&raw const maybe_found) {
                    continue;
                }
                let mut value = DirectHandle::<Object>::new();
                if !Object::GetProperty(it, false).internal_To_T_const_85_50569(&raw mut value) {
                    CompileTimeImports::ctor(ret);
                    return;
                }
                if IsString(value.internal_op_deref_const_1a7e3()) {
                    let builtin = internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(
                        value.internal_op_deref_const_1a7e3(),
                        SourceLocation::CurrentIfDebug(),
                    );
                    if String_::IsEqualTo::<0>(
                        builtin.op_arrow(),
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"js-string".as_ptr(),
                            __size_: 9,
                            _of: std::marker::PhantomData,
                        },
                    ) {
                        CompileTimeImports::Add(result, compile_time_import::kJsString);
                        continue;
                    }
                    if enabled_features.has_imported_strings_utf8() {
                        if String_::IsEqualTo::<0>(
                            builtin.op_arrow(),
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"text-encoder".as_ptr(),
                                __size_: 12,
                                _of: std::marker::PhantomData,
                            },
                        ) {
                            CompileTimeImports::Add(result, compile_time_import::kTextEncoder);
                            continue;
                        }
                        if String_::IsEqualTo::<0>(
                            builtin.op_arrow(),
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"text-decoder".as_ptr(),
                                __size_: 12,
                                _of: std::marker::PhantomData,
                            },
                        ) {
                            CompileTimeImports::Add(result, compile_time_import::kTextDecoder);
                            continue;
                        }
                    }
                    if enabled_features.has_custom_descriptors() && (*v8_flags.p()).wasm_js_interop.to_bool() {
                        if String_::IsEqualTo::<0>(
                            builtin.op_arrow(),
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"js-prototypes".as_ptr(),
                                __size_: 13,
                                _of: std::marker::PhantomData,
                            },
                        ) {
                            CompileTimeImports::Add(result, compile_time_import::kJsPrototypes);
                        }
                    }
                }
            }
        }
        // ==================== String constants ====================
        let importedStringConstants =
            DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
                Isolate::factory(isolate),
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"importedStringConstants".as_ptr(),
                    __size_: 23,
                    _of: std::marker::PhantomData,
                },
            ));
        if JSReceiver::HasProperty_Isolate_ptr(
            isolate,
            receiver,
            DirectHandle::<Name>::new_T_669::<String_>(importedStringConstants),
        )
        .FromMaybe(&false)
        {
            let mut constants_value = DirectHandle::<Object>::new();
            if !JSReceiver::GetProperty_DirectHandle_Name(
                isolate,
                receiver,
                DirectHandle::<Name>::new_T_669::<String_>(importedStringConstants),
            )
            .internal_To_T_const_85_50569(&raw mut constants_value)
            {
                CompileTimeImports::ctor(ret);
                return;
            }
            if IsString(constants_value.internal_op_deref_const_1a7e3()) {
                ToUtf8Lossy(
                    isolate,
                    internal_Cast_T_SourceLocation_520_cef79::<Object, String_>(
                        constants_value,
                        SourceLocation::CurrentIfDebug(),
                    ),
                    CompileTimeImports::constants_module(result),
                );
                CompileTimeImports::Add(result, compile_time_import::kStringConstants);
            }
        }
        CompileTimeImports::wasm_ctor_CompileTimeImports_ref_30145(ret, result);
    }
}

pub unsafe fn StartStreamingForTesting(
    isolate: *mut Isolate,
    mut resolver: shared_ptr<CompilationResultResolver, *mut CompilationResultResolver>,
) -> unique_ptr_WasmStreaming {
    let _resolver = rt::guard(&raw mut resolver);
    {
        rt::temp!(t_1, CompileTimeImports);
        rt::temp!(t_2, unique_ptr_WasmStreamingImpl);
        *t_2.p() = make_unique_0679(
            isolate,
            c"StartStreamingForTesting".as_ptr() as *const [i8; 25],
            {
                CompileTimeImports::ctor(t_1.p());
                t_1.live()
            },
            &raw mut resolver,
        );
        make_unique_WasmStreaming_8004(t_2.live())
    }
}

/// Exposes a WebAssembly API to JavaScript through the V8 API.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmJs {
    pub _empty: u8,
}
