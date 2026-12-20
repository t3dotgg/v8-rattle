// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-js.cc, src/wasm/wasm-js.h

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::experimental::fuzztests::modules_fuzztest::{Destroy, New};
use crate::experimental::redline::fast::scope;
use crate::experimental::redline::minimizer::minimizer;
use crate::gen_::src::inspector::protocol::Protocol::Construct;
use crate::include::{v8_isolate, v8_local_handle, v8_object, v8_primitive, v8_template, v8_wasm};
use crate::include::v8_array_buffer::ArrayBufferBase;
use crate::include::v8_callbacks::WasmAsyncSuccess;
use crate::include::v8_container::Array;
use crate::include::v8_context::Context;
use crate::include::v8_data::{Data, FixedArray};
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::{FunctionCallbackInfo, ReturnValue};
use crate::include::v8_isolate::UseCounterFeature;
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_object::SideEffectType;
use crate::include::v8_persistent_handle::{Global, PersistentBase};
use crate::include::v8_promise::{Promise, PromiseResolver};
use crate::include::v8_template::{ConstructorBehavior, FunctionTemplate, ObjectTemplate, Template};
use crate::include::v8_value::Value;
use crate::include::v8_wasm::{
    CompileOptionsBuiltins, CompiledWasmModule, ModuleCachingInterface, WasmModuleCompilation,
    WasmModuleObjectCompileOptions, WasmStreaming,
};
use crate::lib::atomic::MEMORY_ORDER_SEQ_CST;
use crate::lib::functional::{__policy_storage, function, function_72};
use crate::lib::math::isfinite_f64;
use crate::lib::memory::{
    SharedPtrString, UniquePtrInstantiateBytesResultResolver, UniquePtrInstantiationResultResolver,
    UniquePtrWasmModuleCompilationImpl, UniquePtrWasmStreaming, UniquePtrWasmStreamingImpl, make_shared, make_shared_0,
    make_shared_2, make_shared_3, make_unique_with_args_move_2, make_unique_with_args_move_move, shared_ptr,
};
use crate::lib::optional::{NULLOPT, optional};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::TupleIsolatePtr;
use crate::lib::utility::pair;
use crate::lib::variant::VariantValue;
use crate::lib::vector::VectorValueTypeAllocator;
use crate::opaque::{ResizableFlagTag, SharedFlagTag};
use crate::src::api::api::Utils;
use crate::src::api::api_arguments::FunctionCallbackArguments;
use crate::src::api::api_natives::ApiNatives;
use crate::src::base::atomicops::relaxed_memcpy;
use crate::src::base::logging::{check, check_3, unreachable, v8_fatal};
use crate::src::base::macros::bit_cast;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::thread_id::ThreadId;
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::vector::{ConstVector, vector_of_with_size};
use crate::src::builtins::builtins::{Builtin, CppBuiltin};
use crate::src::builtins::builtins_array_gen::Call;
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::codegen::signature::Signature;
use crate::src::common::globals::{
    AllocationHint, AllocationType, DONT_ADAPT, LanguageMode, MAX_INT, MAX_UINT32, MAX_UINT64, NewJSObjectType,
};
use crate::src::copies::base::logging::cmp_eq_impl_thread_id;
use crate::src::copies::lib::memory::{
    make_unique_instantiate_bytes_result_resolver, make_unique_wasm_streaming_impl_i8,
    make_unique_wasm_streaming_impl_str,
};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::{ErrorUtils, FrameSkipMode};
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles::{
    DirectHandle, DirectHandleHeapNumber, DirectHandleNullJSPrototype, Handle, HandleScope, direct_handle_tagged,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeDirectHandleByteArray, MaybeHandle};
use crate::src::heap::factory::{Factory, JSFunctionBuilder};
use crate::src::heap::factory_base::FactoryBase;
use crate::src::init::bootstrapper::install_error;
use crate::src::logging::log_file;
use crate::src::logging::counters::{Counters, Histogram};
use crate::src::numbers::conversions::{double_to_float32, number_to_int32};
use crate::src::objects::{contexts, fixed_array};
use crate::src::objects::backing_store::{BackingStore, GrowMode};
use crate::src::objects::bigint::BigInt;
use crate::src::objects::casting::{cast, try_cast, try_cast_object_direct_handle, try_cast_object_handle};
use crate::src::objects::contexts::{ContextField, NativeContext};
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::fixed_array::{DEFAULT_MODE, TaggedArrayBase};
use crate::src::objects::function_kind::FunctionKind;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{
    HeapObject, is_js_function, is_js_object, is_js_receiver, is_string, is_wasm_exception_package,
    is_wasm_global_object, is_wasm_instance_object, is_wasm_memory_object, is_wasm_module_object, is_wasm_table_object,
    is_wasm_tag_object,
};
use crate::src::objects::instance_type::InstanceType;
use crate::src::objects::js_array_buffer::{JSArrayBuffer, JSTypedArray};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSGlobalObject, JSObject, JSReceiver};
use crate::src::objects::lookup::{LookupIterator, LookupIteratorConfiguration};
use crate::src::objects::managed::{CppGCManaged, CppGCManagedPtr, TypeIdForManaged};
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::object_predicates::is_smi_object;
use crate::src::objects::objects::{Object, WriteBarrierMode, is_callable};
use crate::src::objects::oddball_predicates::{is_null_or_undefined, is_undefined, is_undefined_object};
use crate::src::objects::property::Descriptor;
use crate::src::objects::property_details::{DONT_ENUM, NONE, PropertyAttributes, READ_ONLY, Representation};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{EqualityType, String};
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedSmi, TaggedUnion};
use crate::src::objects::templates::FunctionTemplateInfo;
use crate::src::objects::union::{Union, UnionHeapNumberBigInt};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::runtime::runtime_wasm::to_utf8_lossy;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::wasm::canonical_types::{TypeCanonicalizer, get_type_canonicalizer};
use crate::src::wasm::streaming_decoder::StreamingDecoder;
use crate::src::wasm::value_type::{
    CanonicalSig, CanonicalTypeIndex, CanonicalValueType, RefTypeKind, TypeIndex, ValueKind, ValueType, ValueTypeBase,
    WASM_ANY_REF, WASM_ARRAY_REF, WASM_EQ_REF, WASM_EXN_REF, WASM_EXTERN_REF, WASM_F32, WASM_F64, WASM_FUNC_REF,
    WASM_I31_REF, WASM_I32, WASM_I64, WASM_S128, WASM_STRING_REF, WASM_STRUCT_REF, WASM_VOID, generic_kind,
};
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_constants::WASM_PAGE_SIZE;
use crate::src::wasm::wasm_engine::{
    CompilationResultResolver, CompilationResultResolverVtable, InstantiationResultResolver, WasmEngine,
    get_wasm_engine, max_module_size, max_table_init_entries, max_table_size,
};
use crate::src::wasm::wasm_features::{CompileTimeImport, CompileTimeImports, WasmEnabledFeatures};
use crate::src::wasm::wasm_limits::{
    SPEC_MAX_MEMORY32_PAGES, SPEC_MAX_MEMORY64_PAGES, V8_MAX_WASM_FUNCTION_PARAMS, V8_MAX_WASM_MEMORY64_PAGES,
    V8_MAX_WASM_TABLE_INIT_ENTRIES, V8_MAX_WASM_TABLE_SIZE,
};
use crate::src::wasm::wasm_memory_map_descriptor::WasmMemoryMapDescriptor;
use crate::src::wasm::wasm_module::{
    AddressType, WasmModule, error_string_for_codegen, get_custom_sections, get_exports, get_imports,
    is_wasm_codegen_allowed,
};
use crate::src::wasm::wasm_objects::{
    UnshareStringsMode, WasmDispatchTable, WasmExceptionPackage, WasmExceptionTag, WasmExportedFunction,
    WasmExportedFunctionData, WasmGlobalObject, WasmInstanceObject, WasmMemoryObject, WasmModuleObject,
    WasmSuspendingObject, WasmTableObject, WasmTagObject, WasmTrustedInstanceData, decode_i32_exception_value,
    decode_i64_exception_value, encode_i32_exception_value, encode_i64_exception_value, js_to_wasm_object,
    js_to_wasm_object_wasm_module, new_promising_wasm_function, wasm_to_js_object,
};
use crate::src::wasm::wasm_result::ErrorThrower;

/// Exposes a WebAssembly API to JavaScript through the V8 API.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmJs {
    pub _empty: u8,
}

/// This is the implementation of the public `WasmStreaming` API, see
/// `include/v8-wasm.h`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingImpl {
    pub i_isolate: *mut Isolate,
    pub streaming_decoder: shared_ptr<StreamingDecoder>,
    pub resolver: shared_ptr<CompilationResultResolver>,
}

impl WasmStreamingImpl {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <shared_ptr<CompilationResultResolver>>::destroy(&raw mut (*this).resolver);
        <shared_ptr<StreamingDecoder>>::destroy(&raw mut (*this).streaming_decoder);
    }
}

impl Destroy<(), (), (), 0, 0, 0> for WasmStreamingImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { WasmStreamingImpl::destroy(this) }
}

impl WasmStreamingImpl {
    #[inline]
    pub unsafe fn new(
        isolate: *mut Isolate,
        api_method_name: *const i8,
        compile_imports: *mut CompileTimeImports,
        mut resolver: shared_ptr<CompilationResultResolver>,
    ) -> Self {
        let _resolver = rt::guard(&raw mut resolver);
        let mut this = Self {
            i_isolate: isolate,
            streaming_decoder: rt::room!(shared_ptr<StreamingDecoder>),
            resolver: rt::room!(shared_ptr<CompilationResultResolver>),
        };
        this.streaming_decoder = {
            rt::temp!(t, CompileTimeImports);
            WasmEngine::start_streaming_compilation(
                get_wasm_engine(),
                WasmEnabledFeatures::from_isolate(this.i_isolate),
                {
                    CompileTimeImports::construct_move(t.p(), compile_imports);
                    t.live()
                },
                api_method_name,
                <shared_ptr<CompilationResultResolver>>::new_copy(resolver),
            )
        };
        this.resolver = <shared_ptr<CompilationResultResolver>>::new_move(&raw mut resolver);
        StreamingDecoder::initialize_isolate_specific_info(this.streaming_decoder.arrow(), isolate);
        this
    }

    #[inline]
    pub unsafe fn on_bytes_received(this: *mut Self, bytes: *const u8, size: usize) {
        StreamingDecoder::on_bytes_received(
            (*this).streaming_decoder.arrow(),
            vector_of_with_size::<*const u8, ConstVector<u8>>(bytes, size),
        );
    }

    #[inline]
    pub unsafe fn finish(
        this: *mut Self,
        caching_callback: *const function<*const __policy_storage, *mut ModuleCachingInterface>,
    ) {
        // Finish can only be called on the main thread of the isolate.
        let _cmp = cmp_eq_impl_thread_id(Isolate::thread_id((*this).i_isolate), ThreadId::current());
        rt::check!(_cmp, v8_fatal, c"i_isolate_->thread_id() == base::ThreadId::Current()");
        // Hold a local reference in case the embedder destroys `WasmStreaming`
        // inside `caching_callback`.
        rt::scoped!(
            shared_ptr<StreamingDecoder>,
            streaming_decoder = <shared_ptr<StreamingDecoder>>::new_copy((*this).streaming_decoder)
        );
        StreamingDecoder::finish(streaming_decoder.arrow(), caching_callback, false);
    }

    #[inline]
    pub unsafe fn abort(this: *mut Self, exception: MaybeHandle<UnionHeapNumberBigInt>) {
        let _scope = rt::scoped(HandleScope::new((*this).i_isolate));
        StreamingDecoder::abort((*this).streaming_decoder.arrow());
        // If no exception value is provided, we do not reject the promise. This can
        // happen when streaming compilation gets aborted when no script execution
        // is allowed anymore, e.g. when a browser tab gets refreshed.
        if exception.base.is_null() {
            return;
        }
        let object = (*this).resolver.arrow();
        ((**(object as *const *const CompilationResultResolverVtable)).on_compilation_failed)(
            object,
            rt::same_bytes(DirectHandle::<UnionHeapNumberBigInt>::from_handle(exception.to_handle_checked())),
        );
    }

    #[inline]
    pub unsafe fn set_more_functions_can_be_serialized_callback(
        this: *mut Self,
        callback: *mut function<*const __policy_storage, *mut CompiledWasmModule>,
    ) {
        {
            rt::temp!(t, WasmStreamingImplSetMoreFunctionsCanBeSerializedCallbackClosure);
            rt::temp!(t_2, function_72);
            StreamingDecoder::set_more_functions_can_be_serialized_callback((*this).streaming_decoder.arrow(), {
                function_72::construct_2::<
                    *mut WasmStreamingImplSetMoreFunctionsCanBeSerializedCallbackClosure,
                    WasmStreamingImplSetMoreFunctionsCanBeSerializedCallbackClosure,
                >(t_2.p(), {
                    *t.p() = WasmStreamingImplSetMoreFunctionsCanBeSerializedCallbackClosure {
                        callback: function::<*const __policy_storage, *mut CompiledWasmModule>::new_move(callback),
                        url: StreamingDecoder::shared_url((*this).streaming_decoder.arrow()),
                    };
                    t.live()
                });
                t_2.live()
            });
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingImplSetMoreFunctionsCanBeSerializedCallbackClosure {
    pub callback: function<*const __policy_storage, *mut CompiledWasmModule>,
    pub url: SharedPtrString,
}

impl WasmStreamingImplSetMoreFunctionsCanBeSerializedCallbackClosure {
    #[inline]
    pub unsafe fn new_copy(p1: *const Self) -> Self {
        Self {
            callback: function::<*const __policy_storage, *mut CompiledWasmModule>::new_copy(&raw const (*p1).callback),
            url: SharedPtrString::new_copy((*p1).url),
        }
    }

    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        Self {
            callback: function::<*const __policy_storage, *mut CompiledWasmModule>::new_move(&raw mut (*p1).callback),
            url: SharedPtrString::new_move_move(&raw mut (*p1).url),
        }
    }

    #[inline]
    pub unsafe fn call(this: *const Self, native_module: shared_ptr<NativeModule>) {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, CompiledWasmModule);
            CompiledWasmModule::construct(t_2.p(), <shared_ptr<NativeModule>>::new_copy(native_module), {
                <basic_string<i8>>::construct_copy(t.p(), (*this).url.deref());
                t.live()
            });
            function::<*const __policy_storage, *mut CompiledWasmModule>::call_3(
                &raw const (*this).callback,
                t_2.live(),
            );
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SharedPtrString::destroy(&raw mut (*this).url);
        function::<*const __policy_storage, *mut CompiledWasmModule>::destroy(&raw mut (*this).callback);
    }
}

impl rt::Destroy for WasmStreamingImplSetMoreFunctionsCanBeSerializedCallbackClosure {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmStreamingImplSetMoreFunctionsCanBeSerializedCallbackClosure) {
        WasmStreamingImplSetMoreFunctionsCanBeSerializedCallbackClosure::destroy(this)
    }
}

impl WasmStreamingImpl {
    #[inline]
    pub unsafe fn set_has_compiled_module_bytes(this: *mut Self) {
        StreamingDecoder::set_has_compiled_module_bytes((*this).streaming_decoder.arrow());
    }

    #[inline]
    pub unsafe fn set_url(this: *mut Self, url: basic_string_view<i8, CharTraitsI8>) {
        StreamingDecoder::set_url((*this).streaming_decoder.arrow(), url);
    }
}

impl New<*const WasmStreamingImplSetMoreFunctionsCanBeSerializedCallbackClosure, false, (), (), (), false>
    for WasmStreamingImplSetMoreFunctionsCanBeSerializedCallbackClosure
{
    #[inline(always)]
    unsafe fn new(p1: *const Self) -> Self {
        WasmStreamingImplSetMoreFunctionsCanBeSerializedCallbackClosure::new_copy(p1)
    }
}

impl Call<shared_ptr<NativeModule>, ()> for WasmStreamingImplSetMoreFunctionsCanBeSerializedCallbackClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, native_module: shared_ptr<NativeModule>) {
        WasmStreamingImplSetMoreFunctionsCanBeSerializedCallbackClosure::call(this, native_module)
    }
}

impl Destroy<(), (), (), 0, 0, 0> for WasmStreamingImplSetMoreFunctionsCanBeSerializedCallbackClosure {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) {
        WasmStreamingImplSetMoreFunctionsCanBeSerializedCallbackClosure::destroy(this)
    }
}

impl WasmStreaming {
    pub unsafe fn construct(this: *mut Self, mut impl_: UniquePtrWasmStreamingImpl) {
        let _impl = rt::guard(&raw mut impl_);
        (*this).impl_ = UniquePtrWasmStreamingImpl::new_move(&raw mut impl_);
    }
}

impl Construct<UniquePtrWasmStreamingImpl> for WasmStreaming {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, impl_: UniquePtrWasmStreamingImpl) { WasmStreaming::construct(this, impl_) }
}

impl WasmStreaming {
    /// The destructor is defined here because we have a unique_ptr with forward
    /// declaration.
    pub unsafe fn destroy(this: *mut Self) { UniquePtrWasmStreamingImpl::destroy_2::<()>(&raw mut (*this).impl_); }
}

impl Destroy<(), (), (), 0, 0, 0> for WasmStreaming {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { WasmStreaming::destroy(this) }
}

impl WasmStreaming {
    /// *
    /// Pass a new chunk of bytes to WebAssembly streaming compilation.
    /// The buffer passed into {on_bytes_received} is owned by the caller.
    pub unsafe fn on_bytes_received(this: *mut Self, bytes: *const u8, size: usize) {
        WasmStreamingImpl::on_bytes_received((*this).impl_.arrow(), bytes, size);
    }

    /// *
    /// {Finish} should be called after all received bytes where passed to
    /// {on_bytes_received} to tell V8 that there will be no more bytes. {Finish}
    /// must not be called after {Abort} has been called already.
    /// If {set_has_compiled_module_bytes()} was called before, a {caching_callback}
    /// can be passed which can inspect the full received wire bytes and set cached
    /// module bytes which will be deserialized then. This callback will happen
    /// synchronously within this call; the callback is not stored.
    pub unsafe fn finish(
        this: *mut Self,
        caching_callback: *const function<*const __policy_storage, *mut ModuleCachingInterface>,
    ) {
        WasmStreamingImpl::finish((*this).impl_.arrow(), caching_callback);
    }

    /// *
    /// Abort streaming compilation. If {exception} has a value, then the promise
    /// associated with streaming compilation is rejected with that value. If
    /// {exception} does not have value, the promise does not get rejected.
    /// {Abort} must not be called repeatedly, or after {Finish}.
    pub unsafe fn abort(this: *mut Self, mut exception: MaybeLocal<Value>) {
        let mut maybe_exception = MaybeHandle::<UnionHeapNumberBigInt>::new();
        if !exception.is_empty() {
            maybe_exception = MaybeHandle::<UnionHeapNumberBigInt>::from_handle::<UnionHeapNumberBigInt>(cast::<
                Handle<Object>,
                Handle<UnionHeapNumberBigInt>,
                UnionHeapNumberBigInt,
                Object,
            >(
                Utils::open_handle_data(Local::<Value>::deref(&MaybeLocal::<Value>::to_local_checked(
                    &raw mut exception,
                )) as *const Data),
            ));
        }
        WasmStreamingImpl::abort((*this).impl_.arrow(), maybe_exception);
    }

    /// *
    /// Mark that the embedder has (potentially) cached compiled module bytes (i.e.
    /// a serialized {CompiledWasmModule}) that could match this streaming request.
    /// This will cause V8 to skip streaming compilation.
    /// The embedder should then pass a callback to the {Finish} method to pass the
    /// serialized bytes, after potentially checking their validity against the
    /// full received wire bytes.
    pub unsafe fn set_has_compiled_module_bytes(this: *mut Self) {
        WasmStreamingImpl::set_has_compiled_module_bytes((*this).impl_.arrow());
    }

    /// *
    /// Sets a callback which is called whenever a significant number of new
    /// functions are ready for serialization.
    pub unsafe fn set_more_functions_can_be_serialized_callback(
        this: *mut Self,
        callback: *mut function<*const __policy_storage, *mut CompiledWasmModule>,
    ) {
        WasmStreamingImpl::set_more_functions_can_be_serialized_callback(
            (*this).impl_.arrow(),
            &mut rt::scoped(function::<*const __policy_storage, *mut CompiledWasmModule>::new_move(callback)).0,
        );
    }

    /// Sets the UTF-8 encoded source URL for the {Script} object. This must be
    /// called before {Finish}.
    pub unsafe fn set_url(this: *mut Self, url: *const i8, length: usize) {
        WasmStreamingImpl::set_url((*this).impl_.arrow(), basic_string_view::<i8, CharTraitsI8>::with_s(url, length));
    }

    /// *
    /// Unpacks a {WasmStreaming} object wrapped in a {CppGCManaged} for the
    /// embedder. Since the embedder is on the other side of the API, it cannot
    /// unpack the {CppGCManaged} itself.
    pub unsafe fn unpack(isolate: *mut v8_isolate::Isolate, data: Local<Data>) -> shared_ptr<Self> {
        let i_isolate = isolate as *mut Isolate;
        let _scope = rt::scoped(HandleScope::new(i_isolate));
        let managed = cast::<DirectHandle<Object>, DirectHandle<CppGCManaged<Self>>, CppGCManaged<Self>, Object>(
            Utils::open_direct_handle_data(Local::<Data>::deref(&raw const data)),
        );
        let mut streaming =
            CppGCManaged::<Self>::get::<{ TypeIdForManaged::<Self>::VALUE as u32 }>(managed.arrow().arrow().arrow());
        let _streaming = rt::guard(&raw mut streaming);
        CppGCManaged::<Self>::set_managed_object::<{ TypeIdForManaged::<Self>::VALUE as u32 }>(
            managed.arrow().arrow().arrow(),
            <shared_ptr<Self>>::new(),
            i_isolate,
            0,
        );
        core::mem::forget(_streaming);
        streaming
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmModuleCompilationImpl {
    pub resolver: shared_ptr<ImplResolver>,
    pub streaming_decoder: shared_ptr<StreamingDecoder>,
}

impl WasmModuleCompilationImpl {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <shared_ptr<StreamingDecoder>>::destroy(&raw mut (*this).streaming_decoder);
        <shared_ptr<ImplResolver>>::destroy(&raw mut (*this).resolver);
    }
}

impl Destroy<(), (), (), 0, 0, 0> for WasmModuleCompilationImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { WasmModuleCompilationImpl::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImplResolver {
    pub base: CompilationResultResolver,
    pub callback: function<*const __policy_storage, *mut VariantValue>,
}

impl ImplResolver {
    #[inline]
    pub unsafe fn on_compilation_succeeded(this: *mut Self, result: DirectHandle<WasmModuleObject>) {
        function::<*const __policy_storage, *mut VariantValue>::call(
            &raw const (*this).callback,
            VariantValue::new_2::<Local<v8_wasm::WasmModuleObject>>(Utils::to_local_wasm_module_object(result)),
        );
    }

    #[inline]
    pub unsafe fn on_compilation_failed(this: *mut Self, error_reason: DirectHandle<UnionHeapNumberBigInt>) {
        function::<*const __policy_storage, *mut VariantValue>::call(
            &raw const (*this).callback,
            VariantValue::new(Utils::to_local_object(DirectHandle::<Object>::from_direct_handle_js_any(error_reason))),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImplResolverVtable {
    pub on_compilation_succeeded: unsafe fn(*mut ImplResolver, usize),
    pub on_compilation_failed: unsafe fn(*mut ImplResolver, usize),
    pub destroy: unsafe fn(*mut ImplResolver),
    pub delete: unsafe fn(*mut ImplResolver),
}

impl WasmModuleCompilationImpl {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        enabled_features: WasmEnabledFeatures,
        compile_imports: *mut CompileTimeImports,
    ) {
        (*this).resolver = make_shared_2::<ImplResolver>();
        (*this).streaming_decoder = {
            rt::temp!(t, CompileTimeImports);
            WasmEngine::start_streaming_compilation(
                get_wasm_engine(),
                enabled_features,
                {
                    CompileTimeImports::construct_move(t.p(), compile_imports);
                    t.live()
                },
                c"WasmModuleCompilation".as_ptr(),
                <shared_ptr<CompilationResultResolver>>::from_shared_ptr::<ImplResolver>((*this).resolver),
            )
        };
    }

    #[inline]
    pub unsafe fn on_bytes_received(this: *mut Self, bytes: *const u8, size: usize) {
        StreamingDecoder::on_bytes_received(
            (*this).streaming_decoder.arrow(),
            vector_of_with_size::<*const u8, ConstVector<u8>>(bytes, size),
        );
    }

    #[inline]
    pub unsafe fn finish(
        this: *mut Self,
        isolate: *mut v8_isolate::Isolate,
        caching_callback: *const function<*const __policy_storage, *mut ModuleCachingInterface>,
        resolution_callback: *const function<*const __policy_storage, *mut VariantValue>,
    ) {
        function::<*const __policy_storage, *mut VariantValue>::assign(
            &raw mut (*(*this).resolver.arrow()).callback,
            resolution_callback,
        );
        // Hold a local reference in case the embedder destroys
        // `WasmModuleCompilation` inside `caching_callback` or
        // `resolution_callback`.
        rt::scoped!(
            shared_ptr<StreamingDecoder>,
            streaming_decoder = <shared_ptr<StreamingDecoder>>::new_copy((*this).streaming_decoder)
        );
        StreamingDecoder::initialize_isolate_specific_info(streaming_decoder.arrow(), isolate as *mut Isolate);
        // `WasmModuleCompilation` invokes a C++ callback with the compiled
        // `WasmModuleObject` without resolving JS promises or instantiating the
        // module, and Node.js (`DeserializeWasmModule`) relies on synchronous
        // completion when cached module bytes are accepted.
        StreamingDecoder::finish(
            streaming_decoder.arrow(),
            caching_callback,
            /* can_finish_synchronously= */ true,
        );
    }

    #[inline]
    pub unsafe fn abort(this: *mut Self) { StreamingDecoder::abort((*this).streaming_decoder.arrow()); }

    #[inline]
    pub unsafe fn set_more_functions_can_be_serialized_callback(
        this: *mut Self,
        callback: *mut function<*const __policy_storage, *mut CompiledWasmModule>,
    ) {
        {
            rt::temp!(t, ImplSetMoreFunctionsCanBeSerializedCallbackClosure);
            rt::temp!(t_2, function_72);
            StreamingDecoder::set_more_functions_can_be_serialized_callback((*this).streaming_decoder.arrow(), {
                function_72::construct_2::<
                    *mut ImplSetMoreFunctionsCanBeSerializedCallbackClosure,
                    ImplSetMoreFunctionsCanBeSerializedCallbackClosure,
                >(t_2.p(), {
                    *t.p() = ImplSetMoreFunctionsCanBeSerializedCallbackClosure {
                        callback: function::<*const __policy_storage, *mut CompiledWasmModule>::new_move(callback),
                        url: StreamingDecoder::shared_url((*this).streaming_decoder.arrow()),
                    };
                    t.live()
                });
                t_2.live()
            });
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImplSetMoreFunctionsCanBeSerializedCallbackClosure {
    pub callback: function<*const __policy_storage, *mut CompiledWasmModule>,
    pub url: SharedPtrString,
}

impl ImplSetMoreFunctionsCanBeSerializedCallbackClosure {
    #[inline]
    pub unsafe fn new_copy(p1: *const Self) -> Self {
        Self {
            callback: function::<*const __policy_storage, *mut CompiledWasmModule>::new_copy(&raw const (*p1).callback),
            url: SharedPtrString::new_copy((*p1).url),
        }
    }

    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        Self {
            callback: function::<*const __policy_storage, *mut CompiledWasmModule>::new_move(&raw mut (*p1).callback),
            url: SharedPtrString::new_move_move(&raw mut (*p1).url),
        }
    }

    #[inline]
    pub unsafe fn call(this: *const Self, native_module: shared_ptr<NativeModule>) {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, CompiledWasmModule);
            CompiledWasmModule::construct(t_2.p(), <shared_ptr<NativeModule>>::new_copy(native_module), {
                <basic_string<i8>>::construct_copy(t.p(), (*this).url.deref());
                t.live()
            });
            function::<*const __policy_storage, *mut CompiledWasmModule>::call_3(
                &raw const (*this).callback,
                t_2.live(),
            );
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SharedPtrString::destroy(&raw mut (*this).url);
        function::<*const __policy_storage, *mut CompiledWasmModule>::destroy(&raw mut (*this).callback);
    }
}

impl rt::Destroy for ImplSetMoreFunctionsCanBeSerializedCallbackClosure {
    #[inline(always)]
    unsafe fn destroy(this: *mut ImplSetMoreFunctionsCanBeSerializedCallbackClosure) {
        ImplSetMoreFunctionsCanBeSerializedCallbackClosure::destroy(this)
    }
}

impl WasmModuleCompilationImpl {
    #[inline]
    pub unsafe fn set_has_compiled_module_bytes(this: *mut Self) {
        StreamingDecoder::set_has_compiled_module_bytes((*this).streaming_decoder.arrow());
    }

    #[inline]
    pub unsafe fn set_url(this: *mut Self, url: basic_string_view<i8, CharTraitsI8>) {
        StreamingDecoder::set_url((*this).streaming_decoder.arrow(), url);
    }
}

impl ImplResolver {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: CompilationResultResolver::new(),
            callback: function::<*const __policy_storage, *mut VariantValue>::new(),
        };
        this.base.vptr = &raw const IMPL_RESOLVER_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        function::<*const __policy_storage, *mut VariantValue>::destroy(&raw mut (*this).callback);
        CompilationResultResolver::destroy(this as *mut CompilationResultResolver);
    }
}

pub static IMPL_RESOLVER_VTABLE: rt::Const<(rt::VTable<ImplResolverVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ImplResolverVtable {
        on_compilation_succeeded: |p0, p1| unsafe { ImplResolver::on_compilation_succeeded(p0, rt::same_bytes(p1)) },
        on_compilation_failed: |p0, p1| unsafe { ImplResolver::on_compilation_failed(p0, rt::same_bytes(p1)) },
        destroy: ImplResolver::destroy,
        delete: |p0| unsafe {
            ImplResolver::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl log_file::Construct<WasmEnabledFeatures, CompileTimeImports> for WasmModuleCompilationImpl {
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        enabled_features: WasmEnabledFeatures,
        compile_imports: *mut CompileTimeImports,
    ) {
        WasmModuleCompilationImpl::construct(this, enabled_features, compile_imports)
    }
}

impl New<*const ImplSetMoreFunctionsCanBeSerializedCallbackClosure, false, (), (), (), false>
    for ImplSetMoreFunctionsCanBeSerializedCallbackClosure
{
    #[inline(always)]
    unsafe fn new(p1: *const Self) -> Self { ImplSetMoreFunctionsCanBeSerializedCallbackClosure::new_copy(p1) }
}

impl Call<shared_ptr<NativeModule>, ()> for ImplSetMoreFunctionsCanBeSerializedCallbackClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, native_module: shared_ptr<NativeModule>) {
        ImplSetMoreFunctionsCanBeSerializedCallbackClosure::call(this, native_module)
    }
}

impl Destroy<(), (), (), 0, 0, 0> for ImplSetMoreFunctionsCanBeSerializedCallbackClosure {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { ImplSetMoreFunctionsCanBeSerializedCallbackClosure::destroy(this) }
}

impl scope::New for ImplResolver {
    #[inline(always)]
    unsafe fn new() -> Self { ImplResolver::new() }
}

impl Destroy<(), (), (), 0, 0, 0> for ImplResolver {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { ImplResolver::destroy(this) }
}

impl WasmModuleCompilation {
    /// *
    /// Start an asynchronous module compilation, applying the given compile
    /// options. This can be called on any thread. Providing
    /// {CompileOptions::source_url} is equivalent to calling {set_url}.
    /// TODO(clemensb): Add some way to pass enabled features.
    /// TODO(clemensb): Pass enabled features.
    pub unsafe fn construct(this: *mut Self, options: *const WasmModuleObjectCompileOptions) {
        (*this).impl_ = {
            rt::temp!(t, CompileTimeImports);
            make_unique_with_args_move_move::<WasmEnabledFeatures, CompileTimeImports, WasmModuleCompilationImpl>(
                WasmEnabledFeatures::from_flags(),
                {
                    compile_time_imports_from_options(t.p(), options);
                    t.live()
                },
            )
        };
        if !(*options).source_url.empty() {
            WasmModuleCompilationImpl::set_url((*this).impl_.arrow(), (*options).source_url);
        }
    }
}

impl minimizer::Construct<*const WasmModuleObjectCompileOptions> for WasmModuleCompilation {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, options: *const WasmModuleObjectCompileOptions) {
        WasmModuleCompilation::construct(this, options)
    }
}

impl WasmModuleCompilation {
    pub unsafe fn destroy(this: *mut Self) {
        UniquePtrWasmModuleCompilationImpl::destroy_2::<()>(&raw mut (*this).impl_);
    }
}

impl Destroy<(), (), (), 0, 0, 0> for WasmModuleCompilation {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { WasmModuleCompilation::destroy(this) }
}

impl WasmModuleCompilation {
    /// *
    /// Pass a new chunk of bytes to WebAssembly compilation.
    /// The buffer passed into {on_bytes_received} is owned by the caller and will
    /// not be accessed any more after this call returns.
    pub unsafe fn on_bytes_received(this: *mut Self, bytes: *const u8, size: usize) {
        WasmModuleCompilationImpl::on_bytes_received((*this).impl_.arrow(), bytes, size);
    }

    /// *
    /// {Finish} must be called on the main thread after all bytes were passed to
    /// {on_bytes_received}.
    /// It eventually calls the provided callback to deliver the compiled module or
    /// an error. This callback will also be called in foreground, but not
    /// necessarily within this call.
    /// {Finish} must not be called after {Abort} has been called already.
    /// If {set_has_compiled_module_bytes()} was called before, a {caching_callback}
    /// can be passed which can inspect the full received wire bytes and set cached
    /// module bytes which will be deserialized then. This callback will happen
    /// synchronously within this call; the callback is not stored.
    pub unsafe fn finish(
        this: *mut Self,
        isolate: *mut v8_isolate::Isolate,
        caching_callback: *const function<*const __policy_storage, *mut ModuleCachingInterface>,
        resolution_callback: *const function<*const __policy_storage, *mut VariantValue>,
    ) {
        WasmModuleCompilationImpl::finish((*this).impl_.arrow(), isolate, caching_callback, resolution_callback);
    }

    /// *
    /// Abort compilation. This can be called from any thread.
    /// {Abort} must not be called repeatedly, or after {Finish}.
    pub unsafe fn abort(this: *mut Self) { WasmModuleCompilationImpl::abort((*this).impl_.arrow()); }

    /// *
    /// Mark that the embedder has (potentially) cached compiled module bytes (i.e.
    /// a serialized {CompiledWasmModule}) that could match this streaming request.
    /// This will cause V8 to skip streaming compilation.
    /// The embedder should then pass a callback to the {Finish} method to pass the
    /// serialized bytes, after potentially checking their validity against the
    /// full received wire bytes.
    pub unsafe fn set_has_compiled_module_bytes(this: *mut Self) {
        WasmModuleCompilationImpl::set_has_compiled_module_bytes((*this).impl_.arrow());
    }

    /// *
    /// Sets a callback which is called whenever a significant number of new
    /// functions are ready for serialization.
    pub unsafe fn set_more_functions_can_be_serialized_callback(
        this: *mut Self,
        callback: *mut function<*const __policy_storage, *mut CompiledWasmModule>,
    ) {
        WasmModuleCompilationImpl::set_more_functions_can_be_serialized_callback(
            (*this).impl_.arrow(),
            &mut rt::scoped(function::<*const __policy_storage, *mut CompiledWasmModule>::new_move(callback)).0,
        );
    }

    /// Sets the UTF-8 encoded source URL for the {Script} object. This must be
    /// called before {Finish}.
    pub unsafe fn set_url(this: *mut Self, url: *const i8, length: usize) {
        WasmModuleCompilationImpl::set_url(
            (*this).impl_.arrow(),
            basic_string_view::<i8, CharTraitsI8>::with_s(url, length),
        );
    }
}

pub unsafe fn v8_str(isolate: *mut Isolate, str_: *const i8) -> DirectHandle<String> {
    DirectHandle::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        str_,
        AllocationType::Young,
    ))
}

pub unsafe fn get_argument_as_module(
    arg0: DirectHandle<Object>,
    thrower: *mut ErrorThrower,
) -> MaybeDirectHandle<WasmModuleObject> {
    if !is_wasm_module_object(arg0.deref_object()) {
        ErrorThrower::type_error(thrower, c"Argument 0 must be a WebAssembly.Module".as_ptr(), rt::va!());
        return MaybeDirectHandle::new();
    }
    MaybeDirectHandle::from_direct_handle(cast::<
        DirectHandle<Object>,
        DirectHandle<WasmModuleObject>,
        WasmModuleObject,
        Object,
    >(arg0))
}

pub unsafe fn get_first_argument_as_module(
    info: *const FunctionCallbackInfo<Value>,
    thrower: *mut ErrorThrower,
) -> MaybeDirectHandle<WasmModuleObject> {
    get_argument_as_module(
        Utils::open_direct_handle_data(
            Local::<Value>::deref(&FunctionCallbackInfo::<Value>::index(info, 0)) as *const Data
        ),
        thrower,
    )
}

pub unsafe fn get_argument_as_tag(
    arg0: DirectHandle<Object>,
    thrower: *mut ErrorThrower,
) -> MaybeDirectHandle<WasmTagObject> {
    if !is_wasm_tag_object(arg0.deref_object()) {
        ErrorThrower::type_error(thrower, c"Argument 0 must be a WebAssembly.Tag".as_ptr(), rt::va!());
        return MaybeDirectHandle::new();
    }
    MaybeDirectHandle::from_direct_handle(cast::<
        DirectHandle<Object>,
        DirectHandle<WasmTagObject>,
        WasmTagObject,
        Object,
    >(arg0))
}

pub unsafe fn get_first_argument_as_tag(
    info: *const FunctionCallbackInfo<Value>,
    thrower: *mut ErrorThrower,
) -> MaybeDirectHandle<WasmTagObject> {
    get_argument_as_tag(
        Utils::open_direct_handle_data(
            Local::<Value>::deref(&FunctionCallbackInfo::<Value>::index(info, 0)) as *const Data
        ),
        thrower,
    )
}

pub unsafe fn get_and_copy_argument_as_bytes(
    ret: *mut UniqueArray<u8, *const u8>,
    source: DirectHandle<Object>,
    max_length: usize,
    thrower: *mut ErrorThrower,
) {
    let mut buffer = <Tagged<JSArrayBuffer>>::new();
    let start: *const u8;
    let length: usize;
    if try_cast::<TaggedObject, Tagged<JSArrayBuffer>, JSArrayBuffer, Object, (), (), (), (), (), (), false>(
        source.deref_object(),
        &raw mut buffer,
    ) && !*StrongAlias::<SharedFlagTag, bool>::to_bool(&JSArrayBuffer::is_shared(buffer.arrow()))
    {
        // A raw array buffer was passed.
        start = JSArrayBuffer::backing_store(buffer.arrow()) as *const u8;
        length = JSArrayBuffer::get_byte_length(buffer.arrow());
    } else {
        let mut array = <Tagged<JSTypedArray>>::new();
        if try_cast::<TaggedObject, Tagged<JSTypedArray>, JSTypedArray, Object, (), (), (), (), (), (), false>(
            source.deref_object(),
            &raw mut array,
        ) {
            // A TypedArray was passed.
            start = JSTypedArray::data_ptr(array.arrow()) as *const u8;
            length = JSTypedArray::get_byte_length(array.arrow());
        } else {
            ErrorThrower::type_error(thrower, c"Argument 0 must be a buffer source".as_ptr(), rt::va!());
            *ret = UniqueArray::<u8, *const u8>::new();
            return;
        }
    }
    if length == 0 {
        ErrorThrower::compile_error(thrower, c"BufferSource argument is empty".as_ptr(), rt::va!());
        *ret = UniqueArray::<u8, *const u8>::new();
        return;
    }
    if length > max_length {
        // The spec requires a CompileError for implementation-defined limits, see
        // https://webassembly.github.io/spec/js-api/index.html#limits.
        ErrorThrower::compile_error(
            thrower,
            c"buffer source exceeds maximum size of %zu (is %zu)".as_ptr(),
            rt::va!(max_length, length),
        );
        *ret = UniqueArray::<u8, *const u8>::new();
        return;
    }
    // Use relaxed reads (and writes, which is unnecessary here) to avoid TSan
    // reports in case the buffer is shared and is being modified concurrently.
    let mut result = rt::room!(UniqueArray<u8>);
    <UniqueArray<u8>>::new_for_overwrite(&raw mut result, length);
    let _result = rt::guard(&raw mut result);
    relaxed_memcpy(<UniqueArray<u8>>::begin(&raw const result) as *mut i8, start as *const i8, length);
    UniqueArray::<u8, *const u8>::construct_2(ret, &raw mut result);
}

pub unsafe fn get_and_copy_first_argument_as_bytes(
    ret: *mut UniqueArray<u8, *const u8>,
    info: *const FunctionCallbackInfo<Value>,
    max_length: usize,
    thrower: *mut ErrorThrower,
) {
    get_and_copy_argument_as_bytes(
        ret,
        Utils::open_direct_handle_data(
            Local::<Value>::deref(&FunctionCallbackInfo::<Value>::index(info, 0)) as *const Data
        ),
        max_length,
        thrower,
    );
}

pub unsafe fn imports_as_maybe_receiver(ffi: DirectHandle<Object>) -> MaybeDirectHandle<JSReceiver> {
    if is_undefined_object(ffi.deref_object()) {
        return MaybeDirectHandle::new();
    }
    MaybeDirectHandle::from_direct_handle(cast::<DirectHandle<Object>, DirectHandle<JSReceiver>, JSReceiver, Object>(
        ffi,
    ))
}

/// This class resolves the result of WebAssembly.compile. It just places the
/// compilation result in the supplied {promise}.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncCompilationResolver {
    pub base: CompilationResultResolver,
    pub finished: bool,
    pub isolate: *mut v8_isolate::Isolate,
    pub context: Global<Context>,
    pub promise_resolver: Global<PromiseResolver>,
}

impl AsyncCompilationResolver {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const ASYNC_COMPILATION_RESOLVER_VTABLE.0.0.slots as *const rt::Table;
        Global::<PromiseResolver>::destroy(&raw mut (*this).promise_resolver);
        Global::<Context>::destroy(&raw mut (*this).context);
        CompilationResultResolver::destroy(this as *mut CompilationResultResolver);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut v8_isolate::Isolate,
        context: Local<Context>,
        promise_resolver: Local<PromiseResolver>,
    ) {
        *(this as *mut CompilationResultResolver) = CompilationResultResolver::new();
        (*this).base.vptr = &raw const ASYNC_COMPILATION_RESOLVER_VTABLE.0.0.slots as *const rt::Table;
        (*this).finished = false;
        (*this).isolate = isolate;
        (*this).context = Global::<Context>::with_isolate(isolate, context);
        (*this).promise_resolver = Global::<PromiseResolver>::with_isolate(isolate, promise_resolver);
        PersistentBase::<Context>::set_weak(&raw mut (*this).context.base);
        PersistentBase::<PromiseResolver>::annotate_strong_retainer(
            &raw mut (*this).promise_resolver.base,
            GLOBAL_PROMISE_HANDLE.p() as *const i8,
        );
    }

    #[inline]
    pub unsafe fn on_compilation_succeeded(this: *mut Self, result: DirectHandle<WasmModuleObject>) {
        if (*this).finished {
            return;
        }
        (*this).finished = true;
        if (*this).context.base.base.is_empty() {
            return;
        }
        let callback = Isolate::wasm_async_resolve_promise_callback((*this).isolate as *const Isolate);
        rt::check!(callback.is_some(), v8_fatal, c"callback");
        rt::known(callback)(
            (*this).isolate,
            rt::same_bytes(PersistentBase::<Context>::get(&raw const (*this).context.base, (*this).isolate)),
            rt::same_bytes(PersistentBase::<PromiseResolver>::get(
                &raw const (*this).promise_resolver.base,
                (*this).isolate,
            )),
            rt::same_bytes(Utils::to_local_object(cast::<
                DirectHandle<WasmModuleObject>,
                DirectHandle<Object>,
                Object,
                WasmModuleObject,
            >(result))),
            WasmAsyncSuccess::Success as i32,
        );
    }

    #[inline]
    pub unsafe fn on_compilation_failed(this: *mut Self, error_reason: DirectHandle<UnionHeapNumberBigInt>) {
        if (*this).finished {
            return;
        }
        (*this).finished = true;
        if (*this).context.base.base.is_empty() {
            return;
        }
        let callback = Isolate::wasm_async_resolve_promise_callback((*this).isolate as *const Isolate);
        rt::check!(callback.is_some(), v8_fatal, c"callback");
        rt::known(callback)(
            (*this).isolate,
            rt::same_bytes(PersistentBase::<Context>::get(&raw const (*this).context.base, (*this).isolate)),
            rt::same_bytes(PersistentBase::<PromiseResolver>::get(
                &raw const (*this).promise_resolver.base,
                (*this).isolate,
            )),
            rt::same_bytes(Utils::to_local_object(DirectHandle::<Object>::from_direct_handle_js_any(error_reason))),
            WasmAsyncSuccess::Fail as i32,
        );
    }
}

pub static GLOBAL_PROMISE_HANDLE: rt::Const<[i8; 35]> =
    rt::Const::new(rt::chars(b"AsyncCompilationResolver::promise_"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncCompilationResolverVtable {
    pub on_compilation_succeeded: unsafe fn(*mut AsyncCompilationResolver, usize),
    pub on_compilation_failed: unsafe fn(*mut AsyncCompilationResolver, usize),
    pub destroy: unsafe fn(*mut AsyncCompilationResolver),
    pub delete: unsafe fn(*mut AsyncCompilationResolver),
}

pub static ASYNC_COMPILATION_RESOLVER_VTABLE: rt::Const<(rt::VTable<AsyncCompilationResolverVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: AsyncCompilationResolverVtable {
            on_compilation_succeeded: |p0, p1| unsafe {
                AsyncCompilationResolver::on_compilation_succeeded(p0, rt::same_bytes(p1))
            },
            on_compilation_failed: |p0, p1| unsafe {
                AsyncCompilationResolver::on_compilation_failed(p0, rt::same_bytes(p1))
            },
            destroy: AsyncCompilationResolver::destroy,
            delete: |p0| unsafe {
                AsyncCompilationResolver::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

/// This class resolves the result of WebAssembly.instantiate(module, imports).
/// It just places the instantiation result in the supplied {promise}.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstantiateModuleResultResolver {
    pub base: InstantiationResultResolver,
    pub isolate: *mut v8_isolate::Isolate,
    pub context: Global<Context>,
    pub promise_resolver: Global<PromiseResolver>,
}

impl InstantiateModuleResultResolver {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const INSTANTIATE_MODULE_RESULT_RESOLVER_VTABLE.0.0.slots as *const rt::Table;
        Global::<PromiseResolver>::destroy(&raw mut (*this).promise_resolver);
        Global::<Context>::destroy(&raw mut (*this).context);
        InstantiationResultResolver::destroy(this as *mut InstantiationResultResolver);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut v8_isolate::Isolate,
        context: Local<Context>,
        promise_resolver: Local<PromiseResolver>,
    ) {
        *(this as *mut InstantiationResultResolver) = InstantiationResultResolver::new();
        (*this).base.vptr = &raw const INSTANTIATE_MODULE_RESULT_RESOLVER_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate = isolate;
        (*this).context = Global::<Context>::with_isolate(isolate, context);
        (*this).promise_resolver = Global::<PromiseResolver>::with_isolate(isolate, promise_resolver);
        PersistentBase::<Context>::set_weak(&raw mut (*this).context.base);
        PersistentBase::<PromiseResolver>::annotate_strong_retainer(
            &raw mut (*this).promise_resolver.base,
            INSTANTIATE_MODULE_RESULT_RESOLVER_GLOBAL_PROMISE_HANDLE.p() as *const i8,
        );
    }

    #[inline]
    pub unsafe fn on_instantiation_succeeded(this: *mut Self, instance: DirectHandle<WasmInstanceObject>) {
        if (*this).context.base.base.is_empty() {
            return;
        }
        let callback = Isolate::wasm_async_resolve_promise_callback((*this).isolate as *const Isolate);
        rt::check!(!callback.is_none(), v8_fatal, c"(callback) != nullptr");
        rt::known(callback)(
            (*this).isolate,
            rt::same_bytes(PersistentBase::<Context>::get(&raw const (*this).context.base, (*this).isolate)),
            rt::same_bytes(PersistentBase::<PromiseResolver>::get(
                &raw const (*this).promise_resolver.base,
                (*this).isolate,
            )),
            rt::same_bytes(Utils::to_local_object(cast::<
                DirectHandle<WasmInstanceObject>,
                DirectHandle<Object>,
                Object,
                WasmInstanceObject,
            >(instance))),
            WasmAsyncSuccess::Success as i32,
        );
    }

    #[inline]
    pub unsafe fn on_instantiation_failed(this: *mut Self, error_reason: DirectHandle<UnionHeapNumberBigInt>) {
        if (*this).context.base.base.is_empty() {
            return;
        }
        Self::fail_instantiation(
            (*this).isolate,
            PersistentBase::<Context>::get(&raw const (*this).context.base, (*this).isolate),
            PersistentBase::<PromiseResolver>::get(&raw const (*this).promise_resolver.base, (*this).isolate),
            Utils::to_local_object(DirectHandle::<Object>::from_direct_handle_js_any(error_reason)),
        );
    }

    #[inline]
    pub unsafe fn fail_instantiation(
        isolate: *mut v8_isolate::Isolate,
        context: Local<Context>,
        promise_resolver: Local<PromiseResolver>,
        error: Local<Value>,
    ) {
        let callback = Isolate::wasm_async_resolve_promise_callback(isolate as *const Isolate);
        rt::check!(!callback.is_none(), v8_fatal, c"(callback) != nullptr");
        rt::known(callback)(
            isolate,
            rt::same_bytes(context),
            rt::same_bytes(promise_resolver),
            rt::same_bytes(error),
            WasmAsyncSuccess::Fail as i32,
        );
    }
}

pub static INSTANTIATE_MODULE_RESULT_RESOLVER_GLOBAL_PROMISE_HANDLE: rt::Const<[i8; 42]> =
    rt::Const::new(rt::chars(b"InstantiateModuleResultResolver::promise_"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstantiateModuleResultResolverVtable {
    pub on_instantiation_succeeded: unsafe fn(*mut InstantiateModuleResultResolver, usize),
    pub on_instantiation_failed: unsafe fn(*mut InstantiateModuleResultResolver, usize),
    pub destroy: unsafe fn(*mut InstantiateModuleResultResolver),
    pub delete: unsafe fn(*mut InstantiateModuleResultResolver),
}

pub static INSTANTIATE_MODULE_RESULT_RESOLVER_VTABLE: rt::Const<(rt::VTable<InstantiateModuleResultResolverVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: InstantiateModuleResultResolverVtable {
            on_instantiation_succeeded: |p0, p1| unsafe {
                InstantiateModuleResultResolver::on_instantiation_succeeded(p0, rt::same_bytes(p1))
            },
            on_instantiation_failed: |p0, p1| unsafe {
                InstantiateModuleResultResolver::on_instantiation_failed(p0, rt::same_bytes(p1))
            },
            destroy: InstantiateModuleResultResolver::destroy,
            delete: |p0| unsafe {
                InstantiateModuleResultResolver::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

/// This class resolves the result of WebAssembly.instantiate(bytes, imports).
/// For that it creates a new {JSObject} which contains both the provided
/// {WasmModuleObject} and the resulting {WebAssemblyInstanceObject} itself.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstantiateBytesResultResolver {
    pub base: InstantiationResultResolver,
    pub isolate: *mut v8_isolate::Isolate,
    pub context: Global<Context>,
    pub promise_resolver: Global<PromiseResolver>,
    pub module: Global<Value>,
}

impl InstantiateBytesResultResolver {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const INSTANTIATE_BYTES_RESULT_RESOLVER_VTABLE.0.0.slots as *const rt::Table;
        Global::<Value>::destroy(&raw mut (*this).module);
        Global::<PromiseResolver>::destroy(&raw mut (*this).promise_resolver);
        Global::<Context>::destroy(&raw mut (*this).context);
        InstantiationResultResolver::destroy(this as *mut InstantiationResultResolver);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut v8_isolate::Isolate,
        context: Local<Context>,
        promise_resolver: Local<PromiseResolver>,
        module: Local<Value>,
    ) {
        *(this as *mut InstantiationResultResolver) = InstantiationResultResolver::new();
        (*this).base.vptr = &raw const INSTANTIATE_BYTES_RESULT_RESOLVER_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate = isolate;
        (*this).context = Global::<Context>::with_isolate(isolate, context);
        (*this).promise_resolver = Global::<PromiseResolver>::with_isolate(isolate, promise_resolver);
        (*this).module = Global::<Value>::with_isolate(isolate, module);
        PersistentBase::<Context>::set_weak(&raw mut (*this).context.base);
        PersistentBase::<PromiseResolver>::annotate_strong_retainer(
            &raw mut (*this).promise_resolver.base,
            INSTANTIATE_BYTES_RESULT_RESOLVER_GLOBAL_PROMISE_HANDLE.p() as *const i8,
        );
        PersistentBase::<Value>::annotate_strong_retainer(
            &raw mut (*this).module.base,
            GLOBAL_MODULE_HANDLE.p() as *const i8,
        );
    }

    #[inline]
    pub unsafe fn on_instantiation_succeeded(this: *mut Self, instance: DirectHandle<WasmInstanceObject>) {
        if (*this).context.base.base.is_empty() {
            return;
        }
        let i_isolate = (*this).isolate as *mut Isolate;
        // The result is a JSObject with 2 fields which contain the
        // WasmInstanceObject and the WasmModuleObject.
        let result = DirectHandle::<JSObject>::from_handle(Factory::new_js_object(
            Isolate::factory(i_isolate),
            DirectHandle::<JSFunction>::from_handle(Isolate::object_function(i_isolate)),
            AllocationType::Young,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        JSObject::add_property_str(
            i_isolate,
            result,
            c"module".as_ptr(),
            Utils::open_direct_handle_data(Local::<Value>::deref(&PersistentBase::<Value>::get(
                &raw const (*this).module.base,
                (*this).isolate,
            )) as *const Data),
            NONE,
        );
        JSObject::add_property_str(
            i_isolate,
            result,
            c"instance".as_ptr(),
            DirectHandle::<Object>::from_direct_handle_wasm_instance_object(instance),
            NONE,
        );
        let callback = Isolate::wasm_async_resolve_promise_callback(i_isolate);
        rt::check!(callback.is_some(), v8_fatal, c"callback");
        rt::known(callback)(
            (*this).isolate,
            rt::same_bytes(PersistentBase::<Context>::get(&raw const (*this).context.base, (*this).isolate)),
            rt::same_bytes(PersistentBase::<PromiseResolver>::get(
                &raw const (*this).promise_resolver.base,
                (*this).isolate,
            )),
            rt::same_bytes(Local::<Value>::from_local_object(Utils::to_local_js_object(result))),
            WasmAsyncSuccess::Success as i32,
        );
    }

    #[inline]
    pub unsafe fn on_instantiation_failed(this: *mut Self, error_reason: DirectHandle<UnionHeapNumberBigInt>) {
        if (*this).context.base.base.is_empty() {
            return;
        }
        let callback = Isolate::wasm_async_resolve_promise_callback((*this).isolate as *const Isolate);
        rt::check!(callback.is_some(), v8_fatal, c"callback");
        rt::known(callback)(
            (*this).isolate,
            rt::same_bytes(PersistentBase::<Context>::get(&raw const (*this).context.base, (*this).isolate)),
            rt::same_bytes(PersistentBase::<PromiseResolver>::get(
                &raw const (*this).promise_resolver.base,
                (*this).isolate,
            )),
            rt::same_bytes(Utils::to_local_object(DirectHandle::<Object>::from_direct_handle_js_any(error_reason))),
            WasmAsyncSuccess::Fail as i32,
        );
    }
}

pub static INSTANTIATE_BYTES_RESULT_RESOLVER_GLOBAL_PROMISE_HANDLE: rt::Const<[i8; 41]> =
    rt::Const::new(rt::chars(b"InstantiateBytesResultResolver::promise_"));

pub static GLOBAL_MODULE_HANDLE: rt::Const<[i8; 40]> =
    rt::Const::new(rt::chars(b"InstantiateBytesResultResolver::module_"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstantiateBytesResultResolverVtable {
    pub on_instantiation_succeeded: unsafe fn(*mut InstantiateBytesResultResolver, usize),
    pub on_instantiation_failed: unsafe fn(*mut InstantiateBytesResultResolver, usize),
    pub destroy: unsafe fn(*mut InstantiateBytesResultResolver),
    pub delete: unsafe fn(*mut InstantiateBytesResultResolver),
}

pub static INSTANTIATE_BYTES_RESULT_RESOLVER_VTABLE: rt::Const<(rt::VTable<InstantiateBytesResultResolverVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: InstantiateBytesResultResolverVtable {
            on_instantiation_succeeded: |p0, p1| unsafe {
                InstantiateBytesResultResolver::on_instantiation_succeeded(p0, rt::same_bytes(p1))
            },
            on_instantiation_failed: |p0, p1| unsafe {
                InstantiateBytesResultResolver::on_instantiation_failed(p0, rt::same_bytes(p1))
            },
            destroy: InstantiateBytesResultResolver::destroy,
            delete: |p0| unsafe {
                InstantiateBytesResultResolver::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

/// This class is the {CompilationResultResolver} for
/// WebAssembly.instantiate(bytes, imports). When compilation finishes,
/// {async_instantiate} is started on the compilation result.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncInstantiateCompileResultResolver {
    pub base: CompilationResultResolver,
    pub finished: bool,
    pub isolate: *mut v8_isolate::Isolate,
    pub context: Global<Context>,
    pub promise_resolver: Global<PromiseResolver>,
    pub imports: Global<Value>,
}

impl AsyncInstantiateCompileResultResolver {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const ASYNC_INSTANTIATE_COMPILE_RESULT_RESOLVER_VTABLE.0.0.slots as *const rt::Table;
        Global::<Value>::destroy(&raw mut (*this).imports);
        Global::<PromiseResolver>::destroy(&raw mut (*this).promise_resolver);
        Global::<Context>::destroy(&raw mut (*this).context);
        CompilationResultResolver::destroy(this as *mut CompilationResultResolver);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut v8_isolate::Isolate,
        context: Local<Context>,
        promise_resolver: Local<PromiseResolver>,
        imports: Local<Value>,
    ) {
        *(this as *mut CompilationResultResolver) = CompilationResultResolver::new();
        (*this).base.vptr = &raw const ASYNC_INSTANTIATE_COMPILE_RESULT_RESOLVER_VTABLE.0.0.slots as *const rt::Table;
        (*this).finished = false;
        (*this).isolate = isolate;
        (*this).context = Global::<Context>::with_isolate(isolate, context);
        (*this).promise_resolver = Global::<PromiseResolver>::with_isolate(isolate, promise_resolver);
        (*this).imports = Global::<Value>::with_isolate(isolate, imports);
        PersistentBase::<Context>::set_weak(&raw mut (*this).context.base);
        PersistentBase::<PromiseResolver>::annotate_strong_retainer(
            &raw mut (*this).promise_resolver.base,
            ASYNC_INSTANTIATE_COMPILE_RESULT_RESOLVER_GLOBAL_PROMISE_HANDLE.p() as *const i8,
        );
        PersistentBase::<Value>::annotate_strong_retainer(
            &raw mut (*this).imports.base,
            GLOBAL_IMPORTS_HANDLE.p() as *const i8,
        );
    }

    #[inline]
    pub unsafe fn on_compilation_succeeded(this: *mut Self, result: DirectHandle<WasmModuleObject>) {
        if (*this).finished {
            return;
        }
        (*this).finished = true;
        WasmEngine::async_instantiate(
            get_wasm_engine(),
            (*this).isolate as *mut Isolate,
            UniquePtrInstantiationResultResolver::from_unique_ptr::<
                UniquePtrInstantiateBytesResultResolver,
                InstantiateBytesResultResolver,
            >(
                &mut rt::scoped({
                    let a = PersistentBase::<Context>::get(&raw const (*this).context.base, (*this).isolate);
                    let a_2 = PersistentBase::<PromiseResolver>::get(
                        &raw const (*this).promise_resolver.base,
                        (*this).isolate,
                    );
                    make_unique_instantiate_bytes_result_resolver(
                        (*this).isolate,
                        a,
                        a_2,
                        Utils::to_local_object(cast::<
                            DirectHandle<WasmModuleObject>,
                            DirectHandle<Object>,
                            Object,
                            WasmModuleObject,
                        >(result)),
                    )
                })
                .0,
            ),
            result,
            imports_as_maybe_receiver(Utils::open_direct_handle_data(Local::<Value>::deref(
                &PersistentBase::<Value>::get(&raw const (*this).imports.base, (*this).isolate),
            ) as *const Data)),
        );
    }

    #[inline]
    pub unsafe fn on_compilation_failed(this: *mut Self, error_reason: DirectHandle<UnionHeapNumberBigInt>) {
        if (*this).finished {
            return;
        }
        (*this).finished = true;
        if (*this).context.base.base.is_empty() {
            return;
        }
        let callback = Isolate::wasm_async_resolve_promise_callback((*this).isolate as *const Isolate);
        rt::check!(callback.is_some(), v8_fatal, c"callback");
        rt::known(callback)(
            (*this).isolate,
            rt::same_bytes(PersistentBase::<Context>::get(&raw const (*this).context.base, (*this).isolate)),
            rt::same_bytes(PersistentBase::<PromiseResolver>::get(
                &raw const (*this).promise_resolver.base,
                (*this).isolate,
            )),
            rt::same_bytes(Utils::to_local_object(DirectHandle::<Object>::from_direct_handle_js_any(error_reason))),
            WasmAsyncSuccess::Fail as i32,
        );
    }
}

pub static ASYNC_INSTANTIATE_COMPILE_RESULT_RESOLVER_GLOBAL_PROMISE_HANDLE: rt::Const<[i8; 48]> =
    rt::Const::new(rt::chars(b"AsyncInstantiateCompileResultResolver::promise_"));

pub static GLOBAL_IMPORTS_HANDLE: rt::Const<[i8; 47]> =
    rt::Const::new(rt::chars(b"AsyncInstantiateCompileResultResolver::module_"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncInstantiateCompileResultResolverVtable {
    pub on_compilation_succeeded: unsafe fn(*mut AsyncInstantiateCompileResultResolver, usize),
    pub on_compilation_failed: unsafe fn(*mut AsyncInstantiateCompileResultResolver, usize),
    pub destroy: unsafe fn(*mut AsyncInstantiateCompileResultResolver),
    pub delete: unsafe fn(*mut AsyncInstantiateCompileResultResolver),
}

pub static ASYNC_INSTANTIATE_COMPILE_RESULT_RESOLVER_VTABLE: rt::Const<(
    rt::VTable<AsyncInstantiateCompileResultResolverVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AsyncInstantiateCompileResultResolverVtable {
        on_compilation_succeeded: |p0, p1| unsafe {
            AsyncInstantiateCompileResultResolver::on_compilation_succeeded(p0, rt::same_bytes(p1))
        },
        on_compilation_failed: |p0, p1| unsafe {
            AsyncInstantiateCompileResultResolver::on_compilation_failed(p0, rt::same_bytes(p1))
        },
        destroy: AsyncInstantiateCompileResultResolver::destroy,
        delete: |p0| unsafe {
            AsyncInstantiateCompileResultResolver::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

/// Web IDL: '[EnforceRange] unsigned long'
/// https://heycam.github.io/webidl/#EnforceRange
pub unsafe fn enforce_uint32(
    argument_name: *const i8,
    v: DirectHandle<Object>,
    isolate: *mut Isolate,
    thrower: *mut ErrorThrower,
) -> optional<u32> {
    let mut num = DirectHandleHeapNumber::new();
    if !Object::to_number_object_direct_handle(isolate, v).to_handle(&raw mut num) {
        return optional::<u32>::from_nullopt_t_u32(NULLOPT);
    }
    let double_number = Object::number_value(num.deref_3());
    if !isfinite_f64(double_number) {
        ErrorThrower::type_error(thrower, c"%s must be convertible to a valid number".as_ptr(), rt::va!(argument_name));
        return optional::<u32>::from_nullopt_t_u32(NULLOPT);
    }
    if double_number < 0.0 {
        ErrorThrower::type_error(thrower, c"%s must be non-negative".as_ptr(), rt::va!(argument_name));
        return optional::<u32>::from_nullopt_t_u32(NULLOPT);
    }
    if double_number > u32::MAX as f64 {
        ErrorThrower::type_error(thrower, c"%s must be in the unsigned long range".as_ptr(), rt::va!(argument_name));
        return optional::<u32>::from_nullopt_t_u32(NULLOPT);
    }
    optional::from_v(rt::f64_to_u32(double_number))
}

/// First step of address_value_to_u64, for addrtype == "i64".
pub unsafe fn enforce_bigint_uint64(
    argument_name: *const i8,
    v: DirectHandle<Object>,
    isolate: *mut Isolate,
    thrower: *mut ErrorThrower,
) -> optional<usize> {
    let mut bigint = DirectHandle::<BigInt>::new();
    if !BigInt::from_object_direct_handle(isolate, v).to_handle(&raw mut bigint) {
        return optional::<usize>::from_nullopt_t_nullopt_t(NULLOPT);
    }
    let mut lossless = false;
    let result = BigInt::as_uint64(bigint.arrow().arrow().arrow(), &raw mut lossless);
    if !lossless {
        ErrorThrower::type_error(thrower, c"%s must be in u64 range".as_ptr(), rt::va!(argument_name));
        return optional::<usize>::from_nullopt_t_nullopt_t(NULLOPT);
    }
    optional::from_v(result)
}

/// The enum values need to match "WasmCompilationMethod" in
/// tools/metrics/histograms/enums.xml.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CompilationMethod {
    SyncCompilation = 0,
    AsyncCompilation = 1,
    StreamingCompilation = 2,
    AsyncInstantiation = 3,
    StreamingInstantiation = 4,
}

pub unsafe fn record_compilation_method(isolate: *mut Isolate, method: CompilationMethod) {
    Histogram::add_sample(Counters::wasm_compilation_method(Isolate::counters(isolate)), method as i32);
}

/// A scope object with accessors and destructor DCHECKs to be used in
/// implementations of Wasm JS-API methods.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmJSApiScope {
    pub callback_info: *const FunctionCallbackInfo<Value>,
    pub isolate: *mut Isolate,
    pub handle_scope: HandleScope,
    pub thrower: ErrorThrower,
}

impl WasmJSApiScope {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ErrorThrower::destroy(&raw mut (*this).thrower);
        HandleScope::destroy(&raw mut (*this).handle_scope);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, callback_info: *const FunctionCallbackInfo<Value>, api_name: *const i8) {
        (*this).callback_info = callback_info;
        (*this).isolate = FunctionCallbackInfo::<Value>::get_isolate(callback_info) as *mut Isolate;
        (*this).handle_scope = HandleScope::new((*this).isolate);
        ErrorThrower::construct(&raw mut (*this).thrower, (*this).isolate, api_name);
    }

    #[inline]
    pub unsafe fn callback_info(this: *mut Self) -> *const FunctionCallbackInfo<Value> { (*this).callback_info }

    #[inline]
    pub unsafe fn api_name(this: *const Self) -> *const i8 { ErrorThrower::context_name(&raw const (*this).thrower) }

    #[inline]
    pub unsafe fn thrower(this: *mut Self) -> *mut ErrorThrower { &raw mut (*this).thrower }

    #[inline]
    pub unsafe fn isolate_and_thrower(this: *mut Self) -> pair<*mut Isolate, *mut ErrorThrower> {
        pair::<*mut Isolate, *mut ErrorThrower>::with_t1((*this).isolate, &raw mut (*this).thrower)
    }

    /// Accessor for all essential fields. To be decomposed into individual aliases
    /// via structured binding.
    #[inline]
    pub unsafe fn isolates_and_thrower(this: *mut Self) -> TupleIsolatePtr {
        TupleIsolatePtr::with_u(Self::v8_isolate(this), (*this).isolate, &raw mut (*this).thrower)
    }

    #[inline]
    pub unsafe fn v8_isolate(this: *const Self) -> *mut v8_isolate::Isolate {
        (*this).isolate as *mut v8_isolate::Isolate
    }
}

impl rt::Destroy for WasmJSApiScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmJSApiScope) { WasmJSApiScope::destroy(this) }
}

/// Equivalent to WasmJSApiScope for Wasm constructors, which are implemented as
/// CPP builtins rather than v8::FunctionCallbacks.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmJSConstructorScope {
    pub isolate: *mut Isolate,
    pub handle_scope: HandleScope,
    pub thrower: ErrorThrower,
}

impl WasmJSConstructorScope {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ErrorThrower::destroy(&raw mut (*this).thrower);
        HandleScope::destroy(&raw mut (*this).handle_scope);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, api_name: *const i8) {
        (*this).isolate = isolate;
        (*this).handle_scope = HandleScope::new(isolate);
        ErrorThrower::construct(&raw mut (*this).thrower, isolate, api_name);
    }

    #[inline]
    pub unsafe fn assert_exception(this: *const Self) -> TaggedObject {
        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate((*this).isolate).exception().base.base.base)
    }

    #[inline]
    pub unsafe fn thrower(this: *mut Self) -> *mut ErrorThrower { &raw mut (*this).thrower }
}

impl rt::Destroy for WasmJSConstructorScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmJSConstructorScope) { WasmJSConstructorScope::destroy(this) }
}

/// Check that the constructor was invoked with `new`. This is separate from
/// get_derived_map below because argument validation (which can observably call
/// user JS) must happen before reading `new.target.prototype` in get_derived_map.
pub unsafe fn check_construct_call(args: BuiltinArguments, thrower: *mut ErrorThrower, name: *const i8) -> bool {
    if is_undefined(args.new_target().deref_heap_object()) {
        ErrorThrower::type_error(thrower, c"%s must be invoked with 'new'".as_ptr(), rt::va!(name));
        return false;
    }
    true
}

/// Compute the initial or derived map from `target` and `new.target`.
/// Requires check_construct_call to have succeeded first.
pub unsafe fn get_derived_map(isolate: *mut Isolate, args: BuiltinArguments) -> MaybeDirectHandle<Map> {
    MaybeDirectHandle::from_maybe_handle(JSFunction::get_derived_map(
        isolate,
        DirectHandle::<JSFunction>::from_handle(args.target()),
        DirectHandle::<JSReceiver>::from_handle(
            cast::<Handle<HeapObject>, Handle<JSReceiver>, JSReceiver, HeapObject>(args.new_target()),
        ),
    ))
}

/// Adapter to invoke the embedder-supplied Wasm module/instance callback (or
/// the deprecated v8::ExtensionCallback, which expects a
/// v8::FunctionCallbackInfo) from a CPP constructor builtin.
/// Returns true if the callback handled the call (by throwing an exception) and
/// the caller should abort, or false if normal execution should proceed.
/// TODO(crbug.com/572830550): Remove deprecated_callback once embedders have
/// migrated to WasmModuleCallback / WasmInstanceCallback.
pub unsafe fn invoke_wasm_embedder_callback(
    isolate: *mut Isolate,
    callback: Option<unsafe fn(*mut v8_isolate::Isolate, usize) -> bool>,
    deprecated_callback: Option<unsafe fn(*const FunctionCallbackInfo<Value>) -> bool>,
    args: BuiltinArguments,
) -> bool {
    let arg0 = DirectHandle::<Object>::from_handle(args.at_or_undefined(isolate, 1));
    if !callback.is_none()
        && rt::known(callback)(isolate as *mut v8_isolate::Isolate, rt::same_bytes(Utils::to_local_object(arg0)))
    {
        return true;
    }
    if deprecated_callback.is_none() {
        return false;
    }
    // Synthesize a minimal FunctionCallbackInfo with argc, isolate, and arg0.
    let mut values: [usize; (FunctionCallbackArguments::FIRST_JS_ARGUMENT_INDEX + 1) as usize] =
        [0; (FunctionCallbackArguments::FIRST_JS_ARGUMENT_INDEX + 1) as usize];
    values[0] = 1;
    values[5] = isolate as usize;
    values[10] = arg0.deref_object().base.ptr();
    rt::known(deprecated_callback)(&raw mut values as *const FunctionCallbackInfo<Value>)
}

/// WebAssembly.compile(bytes, options) -> Promise
pub unsafe fn web_assembly_compile_impl(info: *const FunctionCallbackInfo<Value>) {
    rt::object!(js_api_scope = WasmJSApiScope::construct(info, c"WebAssembly.compile()".as_ptr()));
    let (isolate, i_isolate, thrower) = WasmJSApiScope::isolates_and_thrower(js_api_scope).parts();
    record_compilation_method(i_isolate, CompilationMethod::AsyncCompilation);
    let context = v8_isolate::Isolate::get_current_context(isolate);
    let mut promise_resolver = Local::<PromiseResolver>::new();
    if !MaybeLocal::<PromiseResolver>::to_local(&PromiseResolver::make(context), &raw mut promise_resolver) {
        return;
    }
    let promise = PromiseResolver::get_promise(Local::<PromiseResolver>::arrow(&raw const promise_resolver));
    ReturnValue::<Value>::set_local::<Promise>(&mut FunctionCallbackInfo::<Value>::get_return_value(info), promise);
    let p = rt::operator_new(size_of::<AsyncCompilationResolver>()) as *mut AsyncCompilationResolver;
    AsyncCompilationResolver::construct(p, isolate, context, promise_resolver);
    rt::scoped!(
        shared_ptr<CompilationResultResolver>,
        resolver = <shared_ptr<CompilationResultResolver>>::with_p_3::<AsyncCompilationResolver>(p)
    );
    let native_context = DirectHandle::<NativeContext>::from_handle(Isolate::native_context(i_isolate));
    if !is_wasm_codegen_allowed(i_isolate, native_context) {
        let error = error_string_for_codegen(
            i_isolate,
            DirectHandle::<contexts::Context>::from_direct_handle_native_context(native_context),
        );
        ErrorThrower::compile_error(
            thrower,
            c"%s".as_ptr(),
            rt::va!(
                rt::scoped(String::to_c_string(error.arrow().arrow().arrow(), std::ptr::null_mut::<usize>())).0.get()
            ),
        );
        let object = resolver.arrow();
        ((**(object as *const *const CompilationResultResolverVtable)).on_compilation_failed)(
            object,
            rt::same_bytes(DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_object(ErrorThrower::reify(
                thrower,
            ))),
        );
        return;
    }
    rt::object!(UniqueArray<u8, *const u8>, bytes = get_and_copy_first_argument_as_bytes(info, max_module_size(), thrower));
    if UniqueArray::<u8, *const u8>::empty(bytes) {
        let object = resolver.arrow();
        ((**(object as *const *const CompilationResultResolverVtable)).on_compilation_failed)(
            object,
            rt::same_bytes(DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_object(ErrorThrower::reify(
                thrower,
            ))),
        );
        return;
    }
    let enabled_features = WasmEnabledFeatures::from_isolate(i_isolate);
    rt::object!(
        CompileTimeImports,
        compile_imports = WasmJs::compile_time_imports_from_argument(
            Utils::open_direct_handle_data(
                Local::<Value>::deref(&FunctionCallbackInfo::<Value>::index(info, 1)) as *const Data
            ),
            i_isolate,
            enabled_features
        )
    );
    if Isolate::has_exception(i_isolate) {
        if Isolate::is_execution_terminating(i_isolate) {
            return;
        }
        let exception = DirectHandle::<UnionHeapNumberBigInt>::with_object_tagged_2(
            cast::<TaggedObject, TaggedUnion<UnionHeapNumberBigInt, TaggedObject>, UnionHeapNumberBigInt, Object>(
                Isolate::exception(i_isolate),
            ),
            i_isolate,
        );
        Isolate::clear_exception(i_isolate);
        let object = resolver.arrow();
        ((**(object as *const *const CompilationResultResolverVtable)).on_compilation_failed)(
            object,
            rt::same_bytes(exception),
        );
        return;
    }
    {
        rt::temp!(t_2, CompileTimeImports);
        rt::temp!(t_3, UniqueArray<u8, *const u8>);
        WasmEngine::async_compile(
            get_wasm_engine(),
            i_isolate,
            enabled_features,
            {
                CompileTimeImports::construct_move(t_2.p(), compile_imports);
                t_2.live()
            },
            <shared_ptr<CompilationResultResolver>>::new_move(&raw mut resolver),
            {
                UniqueArray::<u8, *const u8>::construct(t_3.p(), bytes);
                t_3.live()
            },
            WasmJSApiScope::api_name(js_api_scope),
        );
    }
}

pub unsafe fn wasm_streaming_callback_for_testing(info: *const FunctionCallbackInfo<Value>) {
    rt::object!(js_api_scope = WasmJSApiScope::construct(info, c"WebAssembly.compile()".as_ptr()));
    let thrower = WasmJSApiScope::thrower(js_api_scope);
    rt::scoped!(
        shared_ptr<WasmStreaming>,
        streaming = WasmStreaming::unpack(
            FunctionCallbackInfo::<Value>::get_isolate(info),
            FunctionCallbackInfo::<Value>::data_v2(info)
        )
    );
    // We don't check the buffer length up front, to allow d8 to test that the
    // streaming decoder implementation handles overly large inputs correctly.
    let unlimited: usize = usize::MAX;
    rt::object!(UniqueArray<u8, *const u8>, bytes = get_and_copy_first_argument_as_bytes(info, unlimited, thrower));
    if UniqueArray::<u8, *const u8>::empty(bytes) {
        WasmStreaming::abort(
            streaming.arrow(),
            MaybeLocal::<Value>::from_local_2::<v8_object::Object>(Utils::to_local_js_object(ErrorThrower::reify(
                thrower,
            ))),
        );
        return;
    }
    WasmStreaming::on_bytes_received(
        streaming.arrow(),
        UniqueArray::<u8, *const u8>::begin(bytes),
        UniqueArray::<u8, *const u8>::size(bytes),
    );
    WasmStreaming::finish(
        streaming.arrow(),
        &mut rt::scoped(function::<*const __policy_storage, *mut ModuleCachingInterface>::new()).0,
    );
    check!(!ErrorThrower::error(thrower), c"!thrower.error()");
}

pub unsafe fn wasm_streaming_start_callback(info: *const FunctionCallbackInfo<Value>) {
    let isolate = FunctionCallbackInfo::<Value>::get_isolate(info) as *mut Isolate;
    let managed =
        cast::<DirectHandle<Object>, DirectHandle<CppGCManaged<WasmStreaming>>, CppGCManaged<WasmStreaming>, Object>(
            Utils::open_direct_handle_data(Local::<Data>::deref(&FunctionCallbackInfo::<Value>::data_v2(info))),
        );
    if !rt::scoped(CppGCManaged::<WasmStreaming>::get::<{ TypeIdForManaged::<WasmStreaming>::VALUE as u32 }>(
        managed.arrow().arrow().arrow(),
    ))
    .0
    .to_bool()
    {
        return;
    }
    rt::known(Isolate::wasm_streaming_callback(isolate))(info);
}

pub unsafe fn wasm_streaming_promise_failed_callback(info: *const FunctionCallbackInfo<Value>) {
    rt::scoped!(
        shared_ptr<WasmStreaming>,
        streaming = WasmStreaming::unpack(
            FunctionCallbackInfo::<Value>::get_isolate(info),
            FunctionCallbackInfo::<Value>::data_v2(info)
        )
    );
    if !streaming.to_bool() {
        return;
    }
    WasmStreaming::abort(
        streaming.arrow(),
        MaybeLocal::<Value>::from_local(FunctionCallbackInfo::<Value>::index(info, 0)),
    );
}

pub unsafe fn start_async_compilation_with_resolver(
    js_api_scope: *mut WasmJSApiScope,
    response_or_promise: Local<Value>,
    options_arg: DirectHandle<Object>,
    mut resolver: shared_ptr<CompilationResultResolver>,
) {
    let _resolver = rt::guard(&raw mut resolver);
    let (isolate, i_isolate, thrower) = WasmJSApiScope::isolates_and_thrower(js_api_scope).parts();
    let context = v8_isolate::Isolate::get_current_context(isolate);
    let native_context = DirectHandle::<NativeContext>::from_handle(Isolate::native_context(i_isolate));
    if !is_wasm_codegen_allowed(i_isolate, native_context) {
        let error = error_string_for_codegen(
            i_isolate,
            DirectHandle::<contexts::Context>::from_direct_handle_native_context(native_context),
        );
        ErrorThrower::compile_error(
            thrower,
            c"%s".as_ptr(),
            rt::va!(
                rt::scoped(String::to_c_string(error.arrow().arrow().arrow(), std::ptr::null_mut::<usize>())).0.get()
            ),
        );
        let object = resolver.arrow();
        ((**(object as *const *const CompilationResultResolverVtable)).on_compilation_failed)(
            object,
            rt::same_bytes(DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_object(ErrorThrower::reify(
                thrower,
            ))),
        );
        return;
    }
    let enabled_features = WasmEnabledFeatures::from_isolate(i_isolate);
    rt::object!(
        CompileTimeImports,
        compile_imports = WasmJs::compile_time_imports_from_argument(options_arg, i_isolate, enabled_features)
    );
    if Isolate::has_exception(i_isolate) {
        if Isolate::is_execution_terminating(i_isolate) {
            return;
        }
        let exception = DirectHandle::<UnionHeapNumberBigInt>::with_object_tagged_2(
            cast::<TaggedObject, TaggedUnion<UnionHeapNumberBigInt, TaggedObject>, UnionHeapNumberBigInt, Object>(
                Isolate::exception(i_isolate),
            ),
            i_isolate,
        );
        Isolate::clear_exception(i_isolate);
        let object = resolver.arrow();
        ((**(object as *const *const CompilationResultResolverVtable)).on_compilation_failed)(
            object,
            rt::same_bytes(exception),
        );
        return;
    }
    // Allocate the streaming decoder in a CppGCManaged so we can pass it to the
    // embedder.
    rt::scoped!(
        shared_ptr<WasmStreaming>,
        streaming = make_shared::<*mut UniquePtrWasmStreamingImpl, WasmStreaming, UniquePtrWasmStreamingImpl>(
            &mut rt::scoped(make_unique_wasm_streaming_impl_str(
                i_isolate,
                WasmJSApiScope::api_name(js_api_scope),
                compile_imports,
                &raw mut resolver
            ))
            .0
        )
    );
    let data = DirectHandle::<CppGCManaged<WasmStreaming>>::from_handle(CppGCManaged::<WasmStreaming>::create(
        i_isolate,
        0,
        <shared_ptr<WasmStreaming>>::new_copy(streaming),
        AllocationType::Young,
    ));
    let callback_data = Utils::convert::<Object, Data>(cast::<
        DirectHandle<CppGCManaged<WasmStreaming>>,
        DirectHandle<Object>,
        Object,
        CppGCManaged<WasmStreaming>,
    >(data));
    let mut compile_callback = Local::<Function>::new();
    let mut reject_callback = Local::<Function>::new();
    if !MaybeLocal::<Function>::to_local(
        &Function::make(
            context,
            Some(wasm_streaming_start_callback),
            callback_data,
            1,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
        ),
        &raw mut compile_callback,
    ) || !MaybeLocal::<Function>::to_local(
        &Function::make(
            context,
            Some(wasm_streaming_promise_failed_callback),
            callback_data,
            1,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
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
    let mut input_resolver = Local::<PromiseResolver>::new();
    if !MaybeLocal::<PromiseResolver>::to_local(&PromiseResolver::make(context), &raw mut input_resolver)
        || PromiseResolver::resolve(
            Local::<PromiseResolver>::arrow(&raw const input_resolver),
            context,
            response_or_promise,
        )
        .is_nothing()
    {
        return;
    }
    // Calling `then` on the promise can fail if the user monkey-patched stuff,
    // see https://crbug.com/374820218 / https://crbug.com/396461004.
    // If this does not fail, then the {compile_callback} will start streaming
    // compilation, which will eventually resolve the promise we set as result
    // value.
    if Promise::then_with_on_rejected(
        Local::<Promise>::arrow(&PromiseResolver::get_promise(Local::<PromiseResolver>::arrow(
            &raw const input_resolver,
        ))),
        context,
        compile_callback,
        reject_callback,
    )
    .is_empty()
    {
        WasmStreaming::abort(streaming.arrow(), MaybeLocal::<Value>::new());
    }
}

/// WebAssembly.compileStreaming(Response | Promise<Response>, options)
///   -> Promise<WebAssembly.Module>
pub unsafe fn web_assembly_compile_streaming(info: *const FunctionCallbackInfo<Value>) {
    rt::object!(js_api_scope = WasmJSApiScope::construct(info, c"WebAssembly.compileStreaming()".as_ptr()));
    let (isolate, i_isolate, _) = WasmJSApiScope::isolates_and_thrower(js_api_scope).parts();
    record_compilation_method(i_isolate, CompilationMethod::StreamingCompilation);
    let context = v8_isolate::Isolate::get_current_context(isolate);
    // Create and assign the return value of this function.
    let mut promise_resolver = Local::<PromiseResolver>::new();
    if !MaybeLocal::<PromiseResolver>::to_local(&PromiseResolver::make(context), &raw mut promise_resolver) {
        return;
    }
    let promise = PromiseResolver::get_promise(Local::<PromiseResolver>::arrow(&raw const promise_resolver));
    ReturnValue::<Value>::set_local::<Promise>(&mut FunctionCallbackInfo::<Value>::get_return_value(info), promise);
    // Prepare the CompilationResultResolver for the compilation.
    rt::scoped!(
        shared_ptr<AsyncCompilationResolver>,
        resolver = make_shared_0::<
            *mut v8_isolate::Isolate,
            Local<Context>,
            Local<PromiseResolver>,
            AsyncCompilationResolver,
            *mut *mut v8_isolate::Isolate,
            *mut Local<Context>,
            *mut Local<PromiseResolver>,
        >(isolate, context, promise_resolver)
    );
    start_async_compilation_with_resolver(
        js_api_scope,
        FunctionCallbackInfo::<Value>::index(info, 0),
        Utils::open_direct_handle_data(
            Local::<Value>::deref(&FunctionCallbackInfo::<Value>::index(info, 1)) as *const Data
        ),
        <shared_ptr<CompilationResultResolver>>::from_shared_ptr::<AsyncCompilationResolver>(resolver),
    );
}

/// WebAssembly.validate(bytes, options) -> bool
pub unsafe fn web_assembly_validate_impl(info: *const FunctionCallbackInfo<Value>) {
    rt::object!(js_api_scope = WasmJSApiScope::construct(info, c"WebAssembly.validate()".as_ptr()));
    let pair { first: isolate, second: thrower } = WasmJSApiScope::isolate_and_thrower(js_api_scope);
    let mut return_value = FunctionCallbackInfo::<Value>::get_return_value(info);
    // Always copy. Even if the buffer isn't shared,
    // {WasmJs::compile_time_imports_from_argument} could detach it.
    rt::object!(UniqueArray<u8, *const u8>, bytes = get_and_copy_first_argument_as_bytes(info, max_module_size(), thrower));
    if UniqueArray::<u8, *const u8>::empty(bytes) {
        // Propagate anything except wasm exceptions.
        if !ErrorThrower::wasm_error(thrower) {
            return;
        }
        // Clear wasm exceptions; return false instead.
        ErrorThrower::reset(thrower);
        ReturnValue::<Value>::set_bool(&raw mut return_value, false);
        return;
    }
    let enabled_features = WasmEnabledFeatures::from_isolate(isolate);
    rt::object!(
        CompileTimeImports,
        compile_imports = WasmJs::compile_time_imports_from_argument(
            Utils::open_direct_handle_data(
                Local::<Value>::deref(&FunctionCallbackInfo::<Value>::index(info, 1)) as *const Data
            ),
            isolate,
            enabled_features
        )
    );
    if Isolate::has_exception(isolate) {
        if Isolate::is_execution_terminating(isolate) {
            return;
        }
        Isolate::clear_exception(isolate);
        ReturnValue::<Value>::set_bool(&raw mut return_value, false);
        return;
    }
    let validated: bool = {
        rt::temp!(t_2, CompileTimeImports);
        WasmEngine::sync_validate(
            get_wasm_engine(),
            isolate,
            enabled_features,
            {
                CompileTimeImports::construct_move(t_2.p(), compile_imports);
                t_2.live()
            },
            ConstVector::<u8>::from_span(UniqueArray::<u8, *const u8>::as_span(bytes)),
        )
    };
    ReturnValue::<Value>::set_bool(&raw mut return_value, validated);
}

/// new WebAssembly.Module(bytes, options) -> WebAssembly.Module
pub unsafe fn builtin_impl_web_assembly_module(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    rt::object!(js_api_scope = WasmJSConstructorScope::construct(isolate, c"WebAssembly.Module()".as_ptr()));
    let thrower = WasmJSConstructorScope::thrower(js_api_scope);
    if invoke_wasm_embedder_callback(
        isolate,
        Isolate::wasm_module_callback(isolate),
        Isolate::deprecated_wasm_module_callback(isolate),
        args,
    ) {
        return WasmJSConstructorScope::assert_exception(js_api_scope);
    }
    record_compilation_method(isolate, CompilationMethod::SyncCompilation);
    if !check_construct_call(args, thrower, c"WebAssembly.Module".as_ptr()) {
        return WasmJSConstructorScope::assert_exception(js_api_scope);
    }
    let native_context = DirectHandle::<NativeContext>::from_handle(Isolate::native_context(isolate));
    if !is_wasm_codegen_allowed(isolate, native_context) {
        let error = error_string_for_codegen(
            isolate,
            DirectHandle::<contexts::Context>::from_direct_handle_native_context(native_context),
        );
        ErrorThrower::compile_error(
            thrower,
            c"%s".as_ptr(),
            rt::va!(
                rt::scoped(String::to_c_string(error.arrow().arrow().arrow(), std::ptr::null_mut::<usize>())).0.get()
            ),
        );
        return WasmJSConstructorScope::assert_exception(js_api_scope);
    }
    rt::object!(UniqueArray<u8, *const u8>, bytes = get_and_copy_argument_as_bytes(DirectHandle::<Object>::from_handle(args.at_or_undefined(isolate, 1)), max_module_size(), thrower));
    if UniqueArray::<u8, *const u8>::empty(bytes) {
        return WasmJSConstructorScope::assert_exception(js_api_scope);
    }
    let enabled_features = WasmEnabledFeatures::from_isolate(isolate);
    rt::object!(
        CompileTimeImports,
        compile_imports = WasmJs::compile_time_imports_from_argument(
            DirectHandle::<Object>::from_handle(args.at_or_undefined(isolate, 2)),
            isolate,
            enabled_features
        )
    );
    if Isolate::has_exception(isolate) {
        // TODO(14179): Does this need different error message handling?
        return WasmJSConstructorScope::assert_exception(js_api_scope);
    }
    let mut map = DirectHandle::<Map>::new();
    if !get_derived_map(isolate, args).to_handle(&raw mut map) {
        return WasmJSConstructorScope::assert_exception(js_api_scope);
    }
    let mut module_obj = DirectHandle::<WasmModuleObject>::new();
    if {
        rt::temp!(t, CompileTimeImports);
        rt::temp!(t_2, UniqueArray<u8, *const u8>);
        !WasmEngine::sync_compile(
            get_wasm_engine(),
            isolate,
            enabled_features,
            {
                CompileTimeImports::construct_move(t.p(), compile_imports);
                t.live()
            },
            thrower,
            {
                UniqueArray::<u8, *const u8>::construct(t_2.p(), bytes);
                t_2.live()
            },
            basic_string_view::<i8, CharTraitsI8>::new(),
            MaybeDirectHandle::<Map>::from_direct_handle(map),
        )
        .to_handle(&raw mut module_obj)
    } {
        return WasmJSConstructorScope::assert_exception(js_api_scope);
    }
    TaggedObject::from_tagged_impl(module_obj.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn WebAssemblyModule(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // new WebAssembly.Module(bytes, options) -> WebAssembly.Module
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_web_assembly_module(args, isolate).base.ptr()
    }
}

/// WebAssembly.Module.imports(module) -> Array<Import>
pub unsafe fn web_assembly_module_imports_impl(info: *const FunctionCallbackInfo<Value>) {
    rt::object!(js_api_scope = WasmJSApiScope::construct(info, c"WebAssembly.Module.imports()".as_ptr()));
    let pair { first: isolate, second: thrower } = WasmJSApiScope::isolate_and_thrower(js_api_scope);
    let mut module_object = DirectHandle::<WasmModuleObject>::new();
    if !get_first_argument_as_module(info, thrower).to_handle(&raw mut module_object) {
        return;
    }
    let imports = get_imports(isolate, module_object);
    ReturnValue::<Value>::set_local::<Array>(
        &mut FunctionCallbackInfo::<Value>::get_return_value(info),
        Utils::to_local_js_array(imports),
    );
}

/// WebAssembly.Module.exports(module) -> Array<Export>
pub unsafe fn web_assembly_module_exports_impl(info: *const FunctionCallbackInfo<Value>) {
    rt::object!(js_api_scope = WasmJSApiScope::construct(info, c"WebAssembly.Module.exports()".as_ptr()));
    let pair { first: isolate, second: thrower } = WasmJSApiScope::isolate_and_thrower(js_api_scope);
    let mut module_object = DirectHandle::<WasmModuleObject>::new();
    if !get_first_argument_as_module(info, thrower).to_handle(&raw mut module_object) {
        return;
    }
    let exports = get_exports(isolate, module_object);
    ReturnValue::<Value>::set_local::<Array>(
        &mut FunctionCallbackInfo::<Value>::get_return_value(info),
        Utils::to_local_js_array(exports),
    );
}

/// WebAssembly.Module.customSections(module, name) -> Array<Section>
pub unsafe fn web_assembly_module_custom_sections_impl(info: *const FunctionCallbackInfo<Value>) {
    rt::object!(js_api_scope = WasmJSApiScope::construct(info, c"WebAssembly.Module.customSections()".as_ptr()));
    let pair { first: isolate, second: thrower } = WasmJSApiScope::isolate_and_thrower(js_api_scope);
    let mut module_object = DirectHandle::<WasmModuleObject>::new();
    if !get_first_argument_as_module(info, thrower).to_handle(&raw mut module_object) {
        return;
    }
    let custom_section_name = Utils::open_direct_handle_data(Local::<Value>::deref(
        &FunctionCallbackInfo::<Value>::index(info, 1),
    ) as *const Data);
    if is_undefined_object(custom_section_name.deref_object()) {
        ErrorThrower::type_error(thrower, c"Argument 1 is required".as_ptr(), rt::va!());
        return;
    }
    let mut name = DirectHandle::<String>::new();
    if !Object::to_string_object_direct_handle(isolate, custom_section_name).to_handle(&raw mut name) {
        return;
    }
    let custom_sections = get_custom_sections(isolate, module_object, name, thrower);
    if ErrorThrower::error(thrower) {
        return;
    }
    ReturnValue::<Value>::set_local::<Array>(
        &mut FunctionCallbackInfo::<Value>::get_return_value(info),
        Utils::to_local_js_array(custom_sections),
    );
}

/// new WebAssembly.Instance(module, imports) -> WebAssembly.Instance
pub unsafe fn builtin_impl_web_assembly_instance(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    rt::object!(js_api_scope = WasmJSConstructorScope::construct(isolate, c"WebAssembly.Instance()".as_ptr()));
    let thrower = WasmJSConstructorScope::thrower(js_api_scope);
    record_compilation_method(isolate, CompilationMethod::AsyncInstantiation);
    Isolate::count_usage(isolate, UseCounterFeature::WebAssemblyInstantiation);
    if invoke_wasm_embedder_callback(
        isolate,
        Isolate::wasm_instance_callback(isolate),
        Isolate::deprecated_wasm_instance_callback(isolate),
        args,
    ) {
        return WasmJSConstructorScope::assert_exception(js_api_scope);
    }
    if !check_construct_call(args, thrower, c"WebAssembly.Instance".as_ptr()) {
        return WasmJSConstructorScope::assert_exception(js_api_scope);
    }
    let mut module_object = DirectHandle::<WasmModuleObject>::new();
    if !get_argument_as_module(DirectHandle::<Object>::from_handle(args.at_or_undefined(isolate, 1)), thrower)
        .to_handle(&raw mut module_object)
    {
        return WasmJSConstructorScope::assert_exception(js_api_scope);
    }
    let ffi = DirectHandle::<Object>::from_handle(args.at_or_undefined(isolate, 2));
    if !is_undefined_object(ffi.deref_object()) && !is_js_receiver(ffi.deref_object()) {
        ErrorThrower::type_error(thrower, c"Argument 1 must be an object".as_ptr(), rt::va!());
        return WasmJSConstructorScope::assert_exception(js_api_scope);
    }
    let mut map = DirectHandle::<Map>::new();
    if !get_derived_map(isolate, args).to_handle(&raw mut map) {
        return WasmJSConstructorScope::assert_exception(js_api_scope);
    }
    let mut instance_obj = DirectHandle::<WasmInstanceObject>::new();
    if !WasmEngine::sync_instantiate(
        get_wasm_engine(),
        isolate,
        thrower,
        module_object,
        imports_as_maybe_receiver(ffi),
        MaybeDirectHandle::<Map>::from_direct_handle(map),
    )
    .to_handle(&raw mut instance_obj)
    {
        return WasmJSConstructorScope::assert_exception(js_api_scope);
    }
    TaggedObject::from_tagged_impl(instance_obj.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn WebAssemblyInstance(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // new WebAssembly.Instance(module, imports) -> WebAssembly.Instance
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_web_assembly_instance(args, isolate).base.ptr()
    }
}

/// WebAssembly.instantiateStreaming(
///     Response | Promise<Response> [, imports [, options]])
///   -> Promise<ResultObject>
/// (where ResultObject has a "module" and an "instance" field)
pub unsafe fn web_assembly_instantiate_streaming(info: *const FunctionCallbackInfo<Value>) {
    rt::object!(js_api_scope = WasmJSApiScope::construct(info, c"WebAssembly.instantiateStreaming()".as_ptr()));
    let (isolate, i_isolate, thrower) = WasmJSApiScope::isolates_and_thrower(js_api_scope).parts();
    record_compilation_method(i_isolate, CompilationMethod::StreamingInstantiation);
    Isolate::count_usage(i_isolate, UseCounterFeature::WebAssemblyInstantiation);
    let context = v8_isolate::Isolate::get_current_context(isolate);
    // Create and assign the return value of this function.
    let mut result_resolver = Local::<PromiseResolver>::new();
    if !MaybeLocal::<PromiseResolver>::to_local(&PromiseResolver::make(context), &raw mut result_resolver) {
        return;
    }
    let promise = PromiseResolver::get_promise(Local::<PromiseResolver>::arrow(&raw const result_resolver));
    ReturnValue::<Value>::set_local::<Promise>(&mut FunctionCallbackInfo::<Value>::get_return_value(info), promise);
    // If info.Length < 2, this will be undefined - see FunctionCallbackInfo.
    let ffi = Utils::open_direct_handle_data(
        Local::<Value>::deref(&FunctionCallbackInfo::<Value>::index(info, 1)) as *const Data
    );
    if !is_undefined_object(ffi.deref_object()) && !is_js_receiver(ffi.deref_object()) {
        ErrorThrower::type_error(thrower, c"Argument 1 must be an object".as_ptr(), rt::va!());
        InstantiateModuleResultResolver::fail_instantiation(
            isolate,
            context,
            result_resolver,
            Local::<Value>::from_local_object(Utils::to_local_js_object(ErrorThrower::reify(thrower))),
        );
        return;
    }
    rt::scoped!(
        shared_ptr<AsyncInstantiateCompileResultResolver>,
        compilation_resolver =
            make_shared_3::<
                *mut v8_isolate::Isolate,
                Local<Context>,
                Local<PromiseResolver>,
                Local<Value>,
                AsyncInstantiateCompileResultResolver,
                *mut v8_isolate::Isolate,
                *mut Local<Context>,
                *mut Local<PromiseResolver>,
                Local<Value>,
            >(isolate, context, result_resolver, FunctionCallbackInfo::<Value>::index(info, 1))
    );
    start_async_compilation_with_resolver(
        js_api_scope,
        FunctionCallbackInfo::<Value>::index(info, 0),
        Utils::open_direct_handle_data(
            Local::<Value>::deref(&FunctionCallbackInfo::<Value>::index(info, 2)) as *const Data
        ),
        <shared_ptr<CompilationResultResolver>>::from_shared_ptr_move_2::<AsyncInstantiateCompileResultResolver>(
            &raw mut compilation_resolver,
        ),
    );
}

pub unsafe fn make_internal_fixed_array(
    isolate: *mut Isolate,
    args: Local<Context>,
    args_3: Local<PromiseResolver>,
    args_4: Local<Value>,
) -> Local<FixedArray> {
    let mut fixed_array =
        DirectHandle::<fixed_array::FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            3,
            AllocationType::Young,
            AllocationHint::new(),
        ));
    let mut index: u32 = 0;
    let add = MakeInternalFixedArrayClosure { fixed_array: &raw mut fixed_array, index: &raw mut index };
    MakeInternalFixedArrayClosure::call(&raw const add, Local::<Data>::from_local_context(args));
    MakeInternalFixedArrayClosure::call(&raw const add, Local::<Data>::from_local_promise_resolver(args_3));
    MakeInternalFixedArrayClosure::call(&raw const add, Local::<Data>::from_local_value(args_4));
    Utils::fixed_array_to_local_direct_handle(fixed_array)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeInternalFixedArrayClosure {
    pub fixed_array: *mut DirectHandle<fixed_array::FixedArray>,
    pub index: *mut u32,
}

impl MakeInternalFixedArrayClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, obj: Local<Data>) {
        <TaggedArrayBase<fixed_array::FixedArray, Object>>::set_value(
            (*(*this).fixed_array).arrow().arrow().arrow() as *mut TaggedArrayBase<fixed_array::FixedArray, Object>,
            {
                let v = *(*this).index;
                *(*this).index = v.wrapping_add(1);
                v
            },
            Utils::open_direct_handle_data(Local::<Data>::deref(&raw const obj)).deref_object(),
            DEFAULT_MODE,
        );
    }
}

/// WebAssembly.instantiate(module, imports) -> WebAssembly.Instance
/// WebAssembly.instantiate(bytes, imports, options) ->
///     {module: WebAssembly.Module, instance: WebAssembly.Instance}
pub unsafe fn web_assembly_instantiate_impl(info: *const FunctionCallbackInfo<Value>) {
    rt::object!(js_api_scope = WasmJSApiScope::construct(info, c"WebAssembly.instantiate()".as_ptr()));
    let (isolate, i_isolate, thrower) = WasmJSApiScope::isolates_and_thrower(js_api_scope).parts();
    Isolate::count_usage(i_isolate, UseCounterFeature::WebAssemblyInstantiation);
    let context = v8_isolate::Isolate::get_current_context(isolate);
    let mut instantiation_promise_resolver = Local::<PromiseResolver>::new();
    if !MaybeLocal::<PromiseResolver>::to_local(
        &PromiseResolver::make(context),
        &raw mut instantiation_promise_resolver,
    ) {
        return;
    }
    let instantiation_promise =
        PromiseResolver::get_promise(Local::<PromiseResolver>::arrow(&raw const instantiation_promise_resolver));
    ReturnValue::<Value>::set_local::<Promise>(
        &mut FunctionCallbackInfo::<Value>::get_return_value(info),
        instantiation_promise,
    );
    let first_arg = Utils::open_direct_handle_data(
        Local::<Value>::deref(&FunctionCallbackInfo::<Value>::index(info, 0)) as *const Data,
    );
    if !is_js_object(first_arg.deref_object()) {
        ErrorThrower::type_error(
            thrower,
            c"Argument 0 must be a buffer source or a WebAssembly.Module object".as_ptr(),
            rt::va!(),
        );
        InstantiateModuleResultResolver::fail_instantiation(
            isolate,
            context,
            instantiation_promise_resolver,
            Local::<Value>::from_local_object(Utils::to_local_js_object(ErrorThrower::reify(thrower))),
        );
        return;
    }
    // If info.Length < 2, this will be undefined - see FunctionCallbackInfo.
    let ffi = Utils::open_direct_handle_data(
        Local::<Value>::deref(&FunctionCallbackInfo::<Value>::index(info, 1)) as *const Data
    );
    if !is_undefined_object(ffi.deref_object()) && !is_js_receiver(ffi.deref_object()) {
        ErrorThrower::type_error(thrower, c"Argument 1 must be an object".as_ptr(), rt::va!());
        InstantiateModuleResultResolver::fail_instantiation(
            isolate,
            context,
            instantiation_promise_resolver,
            Local::<Value>::from_local_object(Utils::to_local_js_object(ErrorThrower::reify(thrower))),
        );
        return;
    }
    if is_wasm_module_object(first_arg.deref_object()) {
        let module_obj =
            cast::<DirectHandle<Object>, DirectHandle<WasmModuleObject>, WasmModuleObject, Object>(first_arg);
        let p = rt::operator_new(size_of::<InstantiateModuleResultResolver>()) as *mut InstantiateModuleResultResolver;
        InstantiateModuleResultResolver::construct(p, isolate, context, instantiation_promise_resolver);
        rt::scoped!(
            UniquePtrInstantiationResultResolver,
            resolver = UniquePtrInstantiationResultResolver::with_p(p as *mut InstantiationResultResolver)
        );
        WasmEngine::async_instantiate(
            get_wasm_engine(),
            i_isolate,
            UniquePtrInstantiationResultResolver::new_move(&raw mut resolver),
            module_obj,
            imports_as_maybe_receiver(ffi),
        );
        return;
    }
    rt::object!(UniqueArray<u8, *const u8>, bytes = get_and_copy_first_argument_as_bytes(info, max_module_size(), thrower));
    if UniqueArray::<u8, *const u8>::empty(bytes) {
        InstantiateModuleResultResolver::fail_instantiation(
            isolate,
            context,
            instantiation_promise_resolver,
            Local::<Value>::from_local_object(Utils::to_local_js_object(ErrorThrower::reify(thrower))),
        );
        return;
    }
    // The first parameter is a buffer source. We start a compilation, and then
    // chain the instantiation to that.
    let mut compilation_promise_resolver = Local::<PromiseResolver>::new();
    if !MaybeLocal::<PromiseResolver>::to_local(&PromiseResolver::make(context), &raw mut compilation_promise_resolver)
    {
        return;
    }
    let compilation_promise =
        PromiseResolver::get_promise(Local::<PromiseResolver>::arrow(&raw const compilation_promise_resolver));
    let instantiate_then_callback = WebAssemblyInstantiateImplClosure { _empty: 0 };
    let then_data = make_internal_fixed_array(
        i_isolate,
        context,
        instantiation_promise_resolver,
        FunctionCallbackInfo::<Value>::index(info, 1),
    );
    let mut then_callback = Local::<Function>::new();
    if !MaybeLocal::<Function>::to_local(
        &Function::make(
            context,
            WebAssemblyInstantiateImplClosure::to_fn(&raw const instantiate_then_callback),
            Local::<Data>::from_local_fixed_array(then_data),
            1,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
        ),
        &raw mut then_callback,
    ) {
        return;
    }
    let reject_instantiation = WebAssemblyInstantiateImplClosure_2 { _empty: 0 };
    let mut reject_callback = Local::<Function>::new();
    if !MaybeLocal::<Function>::to_local(
        &Function::make(
            context,
            WebAssemblyInstantiateImplClosure_2::to_fn(&raw const reject_instantiation),
            Local::<Data>::from_local_promise_resolver(instantiation_promise_resolver),
            1,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
        ),
        &raw mut reject_callback,
    ) {
        return;
    }
    if Promise::then_with_on_rejected(
        Local::<Promise>::arrow(&raw const compilation_promise),
        context,
        then_callback,
        reject_callback,
    )
    .is_empty()
    {
        return;
    }
    let p = rt::operator_new(size_of::<AsyncCompilationResolver>()) as *mut AsyncCompilationResolver;
    AsyncCompilationResolver::construct(p, isolate, context, compilation_promise_resolver);
    rt::scoped!(
        shared_ptr<CompilationResultResolver>,
        compilation_resolver = <shared_ptr<CompilationResultResolver>>::with_p_3::<AsyncCompilationResolver>(p)
    );
    // The first parameter is a buffer source, we have to check if we are allowed
    // to compile it.
    let native_context = DirectHandle::<NativeContext>::from_handle(Isolate::native_context(i_isolate));
    if !is_wasm_codegen_allowed(i_isolate, native_context) {
        let error = error_string_for_codegen(
            i_isolate,
            DirectHandle::<contexts::Context>::from_direct_handle_native_context(native_context),
        );
        ErrorThrower::compile_error(
            thrower,
            c"%s".as_ptr(),
            rt::va!(
                rt::scoped(String::to_c_string(error.arrow().arrow().arrow(), std::ptr::null_mut::<usize>())).0.get()
            ),
        );
        let object = compilation_resolver.arrow();
        ((**(object as *const *const CompilationResultResolverVtable)).on_compilation_failed)(
            object,
            rt::same_bytes(DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_object(ErrorThrower::reify(
                thrower,
            ))),
        );
        return;
    }
    let enabled_features = WasmEnabledFeatures::from_isolate(i_isolate);
    rt::object!(
        CompileTimeImports,
        compile_imports = WasmJs::compile_time_imports_from_argument(
            Utils::open_direct_handle_data(
                Local::<Value>::deref(&FunctionCallbackInfo::<Value>::index(info, 2)) as *const Data
            ),
            i_isolate,
            enabled_features
        )
    );
    if Isolate::has_exception(i_isolate) {
        if Isolate::is_execution_terminating(i_isolate) {
            return;
        }
        let exception = DirectHandle::<UnionHeapNumberBigInt>::with_object_tagged_2(
            cast::<TaggedObject, TaggedUnion<UnionHeapNumberBigInt, TaggedObject>, UnionHeapNumberBigInt, Object>(
                Isolate::exception(i_isolate),
            ),
            i_isolate,
        );
        Isolate::clear_exception(i_isolate);
        let object = compilation_resolver.arrow();
        ((**(object as *const *const CompilationResultResolverVtable)).on_compilation_failed)(
            object,
            rt::same_bytes(exception),
        );
        return;
    }
    {
        rt::temp!(t_2, CompileTimeImports);
        rt::temp!(t_3, UniqueArray<u8, *const u8>);
        WasmEngine::async_compile(
            get_wasm_engine(),
            i_isolate,
            enabled_features,
            {
                CompileTimeImports::construct_move(t_2.p(), compile_imports);
                t_2.live()
            },
            <shared_ptr<CompilationResultResolver>>::new_move(&raw mut compilation_resolver),
            {
                UniqueArray::<u8, *const u8>::construct(t_3.p(), bytes);
                t_3.live()
            },
            WasmJSApiScope::api_name(js_api_scope),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WebAssemblyInstantiateImplClosure {
    pub _empty: u8,
}

impl WebAssemblyInstantiateImplClosure {
    #[inline]
    pub unsafe fn __invoke(info: *const FunctionCallbackInfo<Value>) { Self::call(std::ptr::null::<Self>(), info); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*const FunctionCallbackInfo<Value>)> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, info: *const FunctionCallbackInfo<Value>) {
        let isolate2 = FunctionCallbackInfo::<Value>::get_isolate(info);
        let i_isolate2 = isolate2 as *mut Isolate;
        let _scope = rt::scoped(HandleScope::new(i_isolate2));
        let data = FunctionCallbackInfo::<Value>::data_v2(info).as_fixed_array();
        let context = FixedArray::get(Local::<FixedArray>::arrow(&raw const data), 0).as_context();
        let promise_resolver =
            FixedArray::get(Local::<FixedArray>::arrow(&raw const data), 1).as_value().as_promise_resolver();
        let imports = FixedArray::get(Local::<FixedArray>::arrow(&raw const data), 2).as_value();
        let mut module_obj = DirectHandle::<WasmModuleObject>::new();
        if !try_cast_object_direct_handle::<WasmModuleObject, (), (), (), ()>(
            Utils::open_direct_handle_data(
                Local::<Value>::deref(&FunctionCallbackInfo::<Value>::index(info, 0)) as *const Data
            ),
            &raw mut module_obj,
        ) {
            let callback = Isolate::wasm_async_resolve_promise_callback(i_isolate2);
            rt::check!(callback.is_some(), v8_fatal, c"callback");
            let error = DirectHandle::<JSObject>::from_handle(Factory::new_error_js_function_string_2(
                Isolate::factory(i_isolate2),
                DirectHandle::<JSFunction>::from_handle(Isolate::type_error_function(i_isolate2)),
                v8_str(
                    i_isolate2,
                    c"Illegal call to WebAssembly.instantiate callback: Argument is not a WasmModuleObject".as_ptr(),
                ),
                DirectHandle::<Object>::new(),
            ));
            rt::known(callback)(
                isolate2,
                rt::same_bytes(context),
                rt::same_bytes(promise_resolver),
                rt::same_bytes(Local::<Value>::from_local_object(Utils::to_local_js_object(error))),
                WasmAsyncSuccess::Fail as i32,
            );
            return;
        }
        WasmEngine::async_instantiate(
            get_wasm_engine(),
            i_isolate2,
            UniquePtrInstantiationResultResolver::from_unique_ptr::<
                UniquePtrInstantiateBytesResultResolver,
                InstantiateBytesResultResolver,
            >(
                &mut rt::scoped(make_unique_instantiate_bytes_result_resolver(
                    isolate2,
                    context,
                    promise_resolver,
                    FunctionCallbackInfo::<Value>::index(info, 0),
                ))
                .0,
            ),
            module_obj,
            imports_as_maybe_receiver(Utils::open_direct_handle_data(
                Local::<Value>::deref(&raw const imports) as *const Data
            )),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WebAssemblyInstantiateImplClosure_2 {
    pub _empty: u8,
}

impl WebAssemblyInstantiateImplClosure_2 {
    #[inline]
    pub unsafe fn __invoke(info: *const FunctionCallbackInfo<Value>) { Self::call(std::ptr::null::<Self>(), info); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*const FunctionCallbackInfo<Value>)> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, info: *const FunctionCallbackInfo<Value>) {
        let _scope = rt::scoped(v8_local_handle::HandleScope::new(FunctionCallbackInfo::<Value>::get_isolate(info)));
        let instantiation_promise_resolver =
            FunctionCallbackInfo::<Value>::data_v2(info).as_value().as_promise_resolver();
        Maybe::<bool>::to_checked(&PromiseResolver::reject(
            Local::<PromiseResolver>::arrow(&raw const instantiation_promise_resolver),
            v8_isolate::Isolate::get_current_context(FunctionCallbackInfo::<Value>::get_isolate(info)),
            FunctionCallbackInfo::<Value>::index(info, 0),
        ));
    }
}

/// {address_value_to_u64} as defined in the memory64 js-api spec.
/// Returns std::nullopt on error (exception or error set in the thrower), and
/// the address value otherwise.
pub unsafe fn address_value_to_u64(
    isolate: *mut Isolate,
    thrower: *mut ErrorThrower,
    value: DirectHandle<Object>,
    property_name: *const i8,
    address_type: AddressType,
) -> optional<usize> {
    match address_type {
        AddressType::I32 => {
            let mut t = rt::room!(optional<u32>);
            {
                rt::local!(v, optional<usize>);
                t = enforce_uint32(property_name, value, isolate, thrower);
                optional::<usize>::construct_from_optional_move(v, &raw mut t);
                *v
            }
        }
        AddressType::I64 => enforce_bigint_uint64(property_name, value, isolate, thrower),
    }
}

/// {address_value_to_u64} plus additional bounds checks.
pub unsafe fn address_value_to_bounded_u64(
    isolate: *mut Isolate,
    thrower: *mut ErrorThrower,
    value: DirectHandle<Object>,
    property_name: *const i8,
    address_type: AddressType,
    lower_bound: usize,
    upper_bound: usize,
) -> optional<usize> {
    let mut maybe_address_value = address_value_to_u64(isolate, thrower, value, property_name, address_type);
    if !maybe_address_value.to_bool() {
        return optional::<usize>::from_nullopt_t_nullopt_t(NULLOPT);
    }
    let address_value = *optional::<usize>::deref_mut(&raw mut maybe_address_value);
    if address_value < lower_bound {
        ErrorThrower::range_error(
            thrower,
            c"%s: value %lu is below the lower bound %lx".as_ptr(),
            rt::va!(property_name, address_value, lower_bound),
        );
        return optional::<usize>::from_nullopt_t_nullopt_t(NULLOPT);
    }
    if address_value > upper_bound {
        ErrorThrower::range_error(
            thrower,
            c"%s: value %lu is above the upper bound %lu".as_ptr(),
            rt::va!(property_name, address_value, upper_bound),
        );
        return optional::<usize>::from_nullopt_t_nullopt_t(NULLOPT);
    }
    optional::from_v(address_value)
}

/// Returns std::nullopt on error (exception or error set in the thrower).
/// The inner optional is std::nullopt if the property did not exist, and the
/// address value otherwise.
pub unsafe fn get_optional_address_value(
    isolate: *mut Isolate,
    thrower: *mut ErrorThrower,
    descriptor: DirectHandle<JSReceiver>,
    property: *const i8,
    property_error_name: *const i8,
    address_type: AddressType,
    lower_bound: isize,
    upper_bound: usize,
) -> optional<optional<usize>> {
    let mut value = DirectHandle::<Object>::new();
    if !JSReceiver::get_property_str(isolate, descriptor, property).to_handle_direct_handle(&raw mut value) {
        return optional::from_nullopt_t(NULLOPT);
    }
    // Web IDL: dictionary presence
    // https://heycam.github.io/webidl/#dfn-present
    if is_undefined_object(value.deref_object()) {
        // No exception, but no value either.
        return optional::from_v(optional::<usize>::new_2());
    }
    let mut maybe_address_value = address_value_to_bounded_u64(
        isolate,
        thrower,
        value,
        property_error_name,
        address_type,
        lower_bound as usize,
        upper_bound,
    );
    if !maybe_address_value.to_bool() {
        return optional::from_nullopt_t(NULLOPT);
    }
    optional::<optional<usize>>::from_v_usize_ref(*optional::<usize>::deref_mut(&raw mut maybe_address_value))
}

/// Fetch 'initial' or 'minimum' property from `descriptor`. If both are
/// provided, a type_error is thrown.
/// Returns std::nullopt on error (exception or error set in the thrower).
pub unsafe fn get_initial_or_minimum_property(
    isolate: *mut Isolate,
    thrower: *mut ErrorThrower,
    descriptor: DirectHandle<JSReceiver>,
    address_type: AddressType,
    upper_bound: usize,
) -> optional<usize> {
    let mut maybe_maybe_initial = get_optional_address_value(
        isolate,
        thrower,
        descriptor,
        c"initial".as_ptr(),
        c"Property 'initial'".as_ptr(),
        address_type,
        0,
        upper_bound,
    );
    if !optional::<optional<usize>>::to_bool_2(&raw const maybe_maybe_initial) {
        return optional::<usize>::from_nullopt_t_nullopt_t(NULLOPT);
    }
    let mut maybe_initial = *optional::<optional<usize>>::deref_mut_2(&raw mut maybe_maybe_initial);
    if !maybe_initial.to_bool() {
        ErrorThrower::type_error(thrower, c"Property 'initial' is required".as_ptr(), rt::va!());
        return optional::<usize>::from_nullopt_t_nullopt_t(NULLOPT);
    }
    optional::from_v_ref(*optional::<usize>::deref_mut(&raw mut maybe_initial))
}

pub unsafe fn address_value_from_unsigned(
    isolate: *mut Isolate,
    type_: AddressType,
    value: u32,
) -> DirectHandle<Object> {
    DirectHandle::from_handle(if matches!(type_, AddressType::I64) {
        cast::<Handle<BigInt>, Handle<Object>, Object, BigInt>(BigInt::from_uint64::<Isolate, Factory>(
            isolate,
            value as usize,
            AllocationType::Young,
        ))
    } else {
        Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_uint::<
            Isolate,
            { AllocationType::Young as u8 },
        >(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            value,
        ))
    })
}

pub unsafe fn default_reference_value(isolate: *mut Isolate, type_: ValueType) -> DirectHandle<HeapObject> {
    // Use undefined for JS type (externref) but null for wasm types as wasm does
    // not know undefined.
    if type_.base.is_reference_to(generic_kind::EXTERN) {
        return DirectHandle::from_handle_undefined(FactoryBase::<Factory>::undefined_value(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>
        ));
    } else if !type_.base.use_wasm_null() {
        return DirectHandle::from_handle_null(FactoryBase::<Factory>::null_value(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>
        ));
    }
    DirectHandle::from_handle_wasm_null(FactoryBase::<Factory>::wasm_null(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>
    ))
}

/// Read the address type from a Memory or Table descriptor.
pub unsafe fn get_address_type(
    isolate: *mut Isolate,
    descriptor: DirectHandle<JSReceiver>,
    thrower: *mut ErrorThrower,
) -> optional<AddressType> {
    let mut address_value = DirectHandle::<Object>::new();
    if !JSReceiver::get_property_str(isolate, descriptor, c"address".as_ptr())
        .to_handle_direct_handle(&raw mut address_value)
    {
        return optional::<AddressType>::from_nullopt_t_address_type(NULLOPT);
    }
    if is_undefined_object(address_value.deref_object()) {
        return optional::from_v(AddressType::I32);
    }
    let mut address = DirectHandle::<String>::new();
    if !Object::to_string_object_direct_handle(isolate, address_value).to_handle(&raw mut address) {
        return optional::<AddressType>::from_nullopt_t_address_type(NULLOPT);
    }
    if String::is_equal_to_string_view::<{ EqualityType::WholeString as i32 }>(
        address.arrow().arrow().arrow(),
        basic_string_view::<i8, CharTraitsI8> { __data: c"i64".as_ptr(), __size: 3, _of: std::marker::PhantomData },
    ) {
        return optional::from_v(AddressType::I64);
    }
    if String::is_equal_to_string_view::<{ EqualityType::WholeString as i32 }>(
        address.arrow().arrow().arrow(),
        basic_string_view::<i8, CharTraitsI8> { __data: c"i32".as_ptr(), __size: 3, _of: std::marker::PhantomData },
    ) {
        return optional::from_v(AddressType::I32);
    }
    ErrorThrower::type_error(
        thrower,
        c"Unknown address type '%s'; pass 'i32' or 'i64'".as_ptr(),
        rt::va!(
            rt::scoped(String::to_c_string(address.arrow().arrow().arrow(), std::ptr::null_mut::<usize>())).0.get()
        ),
    );
    optional::<AddressType>::from_nullopt_t_address_type(NULLOPT)
}

/// new WebAssembly.Table(descriptor) -> WebAssembly.Table
pub unsafe fn builtin_impl_web_assembly_table(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    rt::object!(js_api_scope = WasmJSConstructorScope::construct(isolate, c"WebAssembly.Table()".as_ptr()));
    let thrower = WasmJSConstructorScope::thrower(js_api_scope);
    if !check_construct_call(args, thrower, c"WebAssembly.Table".as_ptr()) {
        return WasmJSConstructorScope::assert_exception(js_api_scope);
    }
    let mut descriptor = Handle::<JSReceiver>::new();
    if !try_cast_object_handle::<JSReceiver>(args.at_or_undefined(isolate, 1), &raw mut descriptor) {
        ErrorThrower::type_error(thrower, c"Argument 0 must be a table descriptor".as_ptr(), rt::va!());
        return WasmJSConstructorScope::assert_exception(js_api_scope);
    }
    // Parse the 'element' property of the `descriptor`.
    let mut value = DirectHandle::<Object>::new();
    if !JSReceiver::get_property_str(isolate, DirectHandle::<JSReceiver>::from_handle(descriptor), c"element".as_ptr())
        .to_handle_direct_handle(&raw mut value)
    {
        return WasmJSConstructorScope::assert_exception(js_api_scope);
    }
    let mut string = DirectHandle::<String>::new();
    if !Object::to_string_object_direct_handle(isolate, value).to_handle(&raw mut string) {
        return WasmJSConstructorScope::assert_exception(js_api_scope);
    }
    let enabled_features = WasmEnabledFeatures::from_isolate(isolate);
    // The JS api uses 'anyfunc' instead of 'funcref'.
    let type_: ValueType = if String::is_equal_to_string_view::<{ EqualityType::WholeString as i32 }>(
        string.arrow().arrow().arrow(),
        basic_string_view::<i8, CharTraitsI8> { __data: c"anyfunc".as_ptr(), __size: 7, _of: std::marker::PhantomData },
    ) {
        WASM_FUNC_REF.base.to_value_type()
    } else if String::is_equal_to_string_view::<{ EqualityType::WholeString as i32 }>(
        string.arrow().arrow().arrow(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"externref".as_ptr(),
            __size: 9,
            _of: std::marker::PhantomData,
        },
    ) {
        WASM_EXTERN_REF.base.to_value_type()
    } else if enabled_features.has_stringref()
        && String::is_equal_to_string_view::<{ EqualityType::WholeString as i32 }>(
            string.arrow().arrow().arrow(),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"stringref".as_ptr(),
                __size: 9,
                _of: std::marker::PhantomData,
            },
        )
    {
        WASM_STRING_REF.base.to_value_type()
    } else if String::is_equal_to_string_view::<{ EqualityType::WholeString as i32 }>(
        string.arrow().arrow().arrow(),
        basic_string_view::<i8, CharTraitsI8> { __data: c"anyref".as_ptr(), __size: 6, _of: std::marker::PhantomData },
    ) {
        WASM_ANY_REF.base.to_value_type()
    } else if String::is_equal_to_string_view::<{ EqualityType::WholeString as i32 }>(
        string.arrow().arrow().arrow(),
        basic_string_view::<i8, CharTraitsI8> { __data: c"eqref".as_ptr(), __size: 5, _of: std::marker::PhantomData },
    ) {
        WASM_EQ_REF.base.to_value_type()
    } else if String::is_equal_to_string_view::<{ EqualityType::WholeString as i32 }>(
        string.arrow().arrow().arrow(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"structref".as_ptr(),
            __size: 9,
            _of: std::marker::PhantomData,
        },
    ) {
        WASM_STRUCT_REF.base.to_value_type()
    } else if String::is_equal_to_string_view::<{ EqualityType::WholeString as i32 }>(
        string.arrow().arrow().arrow(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"arrayref".as_ptr(),
            __size: 8,
            _of: std::marker::PhantomData,
        },
    ) {
        WASM_ARRAY_REF.base.to_value_type()
    } else if String::is_equal_to_string_view::<{ EqualityType::WholeString as i32 }>(
        string.arrow().arrow().arrow(),
        basic_string_view::<i8, CharTraitsI8> { __data: c"i31ref".as_ptr(), __size: 6, _of: std::marker::PhantomData },
    ) {
        WASM_I31_REF.base.to_value_type()
    } else {
        ErrorThrower::type_error(
            thrower,
            c"Descriptor property 'element' must be a WebAssembly reference type".as_ptr(),
            rt::va!(),
        );
        return WasmJSConstructorScope::assert_exception(js_api_scope);
    };
    // TODO(14616): Support shared types.
    // Parse the 'address' property of the `descriptor`.
    let mut maybe_address_type =
        get_address_type(isolate, DirectHandle::<JSReceiver>::from_handle(descriptor), thrower);
    if !maybe_address_type.to_bool() {
        return WasmJSConstructorScope::assert_exception(js_api_scope);
    }
    let address_type = *optional::<AddressType>::deref_mut(&raw mut maybe_address_type);
    // Parse the 'initial' or 'minimum' property of the `descriptor`.
    let mut maybe_initial = get_initial_or_minimum_property(
        isolate,
        thrower,
        DirectHandle::<JSReceiver>::from_handle(descriptor),
        address_type,
        max_table_init_entries() as usize,
    );
    if !maybe_initial.to_bool() {
        return WasmJSConstructorScope::assert_exception(js_api_scope);
    }
    const { assert!(V8_MAX_WASM_TABLE_INIT_ENTRIES <= MAX_UINT32 as usize) };
    let initial = *optional::<usize>::deref_mut(&raw mut maybe_initial) as u32;
    // Parse the 'maximum' property of the `descriptor`.
    let no_maximum = MAX_UINT64;
    let mut maybe_maybe_maximum = get_optional_address_value(
        isolate,
        thrower,
        DirectHandle::<JSReceiver>::from_handle(descriptor),
        c"maximum".as_ptr(),
        c"Property 'maximum'".as_ptr(),
        address_type,
        initial as isize,
        no_maximum,
    );
    if !optional::<optional<usize>>::to_bool_2(&raw const maybe_maybe_maximum) {
        return WasmJSConstructorScope::assert_exception(js_api_scope);
    }
    let maybe_maximum = *optional::<optional<usize>>::deref_mut_2(&raw mut maybe_maybe_maximum);
    let canonical_type = CanonicalValueType { base: type_.base };
    let mut initial_value = DirectHandle::<Object>::new();
    let element = DirectHandle::<Object>::from_handle(args.at_or_undefined(isolate, 2));
    if initial > 0 && args.length() >= 3 && !is_undefined_object(element.deref_object()) {
        let mut error_message = std::ptr::null::<i8>();
        if !js_to_wasm_object(isolate, element, canonical_type, &raw mut error_message)
            .to_handle(&raw mut initial_value)
        {
            ErrorThrower::type_error(
                thrower,
                c"Argument 2 must be undefined or a value of type compatible with the type of the new table: %s."
                    .as_ptr(),
                rt::va!(error_message),
            );
            return WasmJSConstructorScope::assert_exception(js_api_scope);
        }
    } else {
        initial_value = DirectHandle::<Object>::from_direct_handle_heap_object(default_reference_value(isolate, type_));
        if initial > 0 && type_.base.is_abstract_ref() {
            match type_.base.generic_kind() {
                generic_kind::STRING => {
                    ErrorThrower::type_error(
                        thrower,
                        c"Missing initial value when creating stringref table".as_ptr(),
                        rt::va!(),
                    );
                    return WasmJSConstructorScope::assert_exception(js_api_scope);
                }
                generic_kind::STRING_VIEW_WTF8 | generic_kind::STRING_VIEW_WTF16 | generic_kind::STRING_VIEW_ITER => {
                    {
                        rt::temp!(t, basic_string<i8>);
                        ErrorThrower::type_error(
                            thrower,
                            c"%s has no JS representation".as_ptr(),
                            rt::va!(<basic_string<i8>>::c_str({
                                ValueTypeBase::name(t.p(), &raw const type_.base);
                                t.live()
                            })),
                        );
                    }
                    return WasmJSConstructorScope::assert_exception(js_api_scope);
                }
                _ => {}
            }
        }
    }
    let mut map = DirectHandle::<Map>::new();
    if !get_derived_map(isolate, args).to_handle(&raw mut map) {
        return WasmJSConstructorScope::assert_exception(js_api_scope);
    }
    let mut dispatch_table = DirectHandle::<WasmDispatchTable>::new();
    // note: unused if previous param is false
    let table_obj = WasmTableObject::make(
        isolate,
        DirectHandle::<WasmTrustedInstanceData>::new(),
        type_,
        canonical_type,
        initial,
        maybe_maximum.base.base.base.base.base.has_value(),
        optional::<usize>::value_or_usize_i32(&raw const maybe_maximum, &mut 0),
        initial_value,
        address_type,
        &raw mut dispatch_table,
        MaybeDirectHandle::<Map>::from_direct_handle(map),
    );
    TaggedObject::from_tagged_impl(table_obj.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn WebAssemblyTable(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // new WebAssembly.Table(descriptor) -> WebAssembly.Table
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_web_assembly_table(args, isolate).base.ptr()
    }
}

/// new WebAssembly.Memory(descriptor) -> WebAssembly.Memory
pub unsafe fn builtin_impl_web_assembly_memory(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    rt::object!(js_api_scope = WasmJSConstructorScope::construct(isolate, c"WebAssembly.Memory()".as_ptr()));
    let thrower = WasmJSConstructorScope::thrower(js_api_scope);
    if !check_construct_call(args, thrower, c"WebAssembly.Memory".as_ptr()) {
        return WasmJSConstructorScope::assert_exception(js_api_scope);
    }
    let mut descriptor = Handle::<JSReceiver>::new();
    if !try_cast_object_handle::<JSReceiver>(args.at_or_undefined(isolate, 1), &raw mut descriptor) {
        ErrorThrower::type_error(thrower, c"Argument 0 must be a memory descriptor".as_ptr(), rt::va!());
        return WasmJSConstructorScope::assert_exception(js_api_scope);
    }
    // Parse the 'address' property of the `descriptor`.
    let mut maybe_address_type =
        get_address_type(isolate, DirectHandle::<JSReceiver>::from_handle(descriptor), thrower);
    if !maybe_address_type.to_bool() {
        return WasmJSConstructorScope::assert_exception(js_api_scope);
    }
    let address_type = *optional::<AddressType>::deref_mut(&raw mut maybe_address_type);
    let max_supported_pages: usize =
        if matches!(address_type, AddressType::I64) { SPEC_MAX_MEMORY64_PAGES } else { SPEC_MAX_MEMORY32_PAGES };
    // {max_supported_pages} will actually be in integer range. That's the type
    // {WasmMemoryObject::New} uses.
    const { assert!(SPEC_MAX_MEMORY32_PAGES < MAX_INT as usize) };
    const { assert!(SPEC_MAX_MEMORY64_PAGES < MAX_INT as usize) };
    // Parse the 'initial' or 'minimum' property of the `descriptor`.
    let mut maybe_initial = get_initial_or_minimum_property(
        isolate,
        thrower,
        DirectHandle::<JSReceiver>::from_handle(descriptor),
        address_type,
        max_supported_pages,
    );
    if !maybe_initial.to_bool() {
        return WasmJSConstructorScope::assert_exception(js_api_scope);
    }
    let initial = *optional::<usize>::deref_mut(&raw mut maybe_initial);
    // Parse the 'maximum' property of the `descriptor`.
    let mut maybe_maybe_maximum = get_optional_address_value(
        isolate,
        thrower,
        DirectHandle::<JSReceiver>::from_handle(descriptor),
        c"maximum".as_ptr(),
        c"Property 'maximum'".as_ptr(),
        address_type,
        initial as isize,
        max_supported_pages,
    );
    if !optional::<optional<usize>>::to_bool_2(&raw const maybe_maybe_maximum) {
        return WasmJSConstructorScope::assert_exception(js_api_scope);
    }
    let mut maybe_maximum = *optional::<optional<usize>>::deref_mut_2(&raw mut maybe_maybe_maximum);
    // Parse the 'shared' property of the `descriptor`.
    let mut value = DirectHandle::<Object>::new();
    if !JSReceiver::get_property_str(isolate, DirectHandle::<JSReceiver>::from_handle(descriptor), c"shared".as_ptr())
        .to_handle_direct_handle(&raw mut value)
    {
        return WasmJSConstructorScope::assert_exception(js_api_scope);
    }
    let shared =
        StrongAlias::<SharedFlagTag, bool>::from_move(Object::boolean_value::<Isolate>(value.deref_object(), isolate));
    // Throw type_error if shared is true, and the descriptor has no "maximum".
    if *StrongAlias::<SharedFlagTag, bool>::to_bool(&raw const shared)
        && !maybe_maximum.base.base.base.base.base.has_value()
    {
        ErrorThrower::type_error(
            thrower,
            c"If shared is true, maximum property should be defined.".as_ptr(),
            rt::va!(),
        );
        return WasmJSConstructorScope::assert_exception(js_api_scope);
    }
    let mut map = DirectHandle::<Map>::new();
    if !get_derived_map(isolate, args).to_handle(&raw mut map) {
        return WasmJSConstructorScope::assert_exception(js_api_scope);
    }
    let mut memory_obj = DirectHandle::<WasmMemoryObject>::new();
    if !WasmMemoryObject::make_i32(
        isolate,
        initial as i32,
        if maybe_maximum.to_bool() {
            *optional::<usize>::deref_mut(&raw mut maybe_maximum) as i32
        } else {
            WasmMemoryObject::NO_MAXIMUM
        },
        shared,
        address_type,
        MaybeDirectHandle::<Map>::from_direct_handle(map),
    )
    .to_handle(&raw mut memory_obj)
    {
        ErrorThrower::range_error(thrower, c"could not allocate memory".as_ptr(), rt::va!());
        return WasmJSConstructorScope::assert_exception(js_api_scope);
    }
    // The JSArrayBuffer will be allocated lazily later.
    TaggedObject::from_tagged_impl(memory_obj.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn WebAssemblyMemory(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // new WebAssembly.Memory(descriptor) -> WebAssembly.Memory
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_web_assembly_memory(args, isolate).base.ptr()
    }
}

/// new WebAssembly.MemoryMapDescriptor(size) -> WebAssembly.MemoryMapDescriptor
pub unsafe fn web_assembly_memory_map_descriptor_impl(info: *const FunctionCallbackInfo<Value>) {
    check_3!((*V8_FLAGS.p()).wasm_memory_control, c"v8_flags.wasm_memory_control");
    rt::object!(js_api_scope = WasmJSApiScope::construct(info, c"WebAssembly.MemoryMapDescriptor()".as_ptr()));
    let (isolate, i_isolate, thrower) = WasmJSApiScope::isolates_and_thrower(js_api_scope).parts();
    if !FunctionCallbackInfo::<Value>::is_construct_call(info) {
        ErrorThrower::type_error(
            thrower,
            c"WebAssembly.MemoryMapDescriptor must be invoked with 'new'".as_ptr(),
            rt::va!(),
        );
        return;
    }
    let mut size = enforce_uint32(
        c"size".as_ptr(),
        Utils::open_direct_handle_data(
            Local::<Value>::deref(&FunctionCallbackInfo::<Value>::index(info, 0)) as *const Data
        ),
        i_isolate,
        thrower,
    );
    if !size.base.base.base.base.base.has_value() {
        return;
    }
    let mut descriptor_obj = Local::<v8_object::Object>::new();
    if !MaybeLocal::<v8_object::Object>::to_local(
        &WasmMemoryMapDescriptor::new_from_anonymous(
            isolate,
            *optional::<u32>::value_mut(&raw mut size) as usize,
            FunctionCallbackInfo::<Value>::this_(info),
        ),
        &raw mut descriptor_obj,
    ) {
        ErrorThrower::runtime_error(thrower, c"Failed to create a MemoryMapDescriptor".as_ptr(), rt::va!());
        return;
    }
    ReturnValue::<Value>::set_local::<v8_object::Object>(
        &mut FunctionCallbackInfo::<Value>::get_return_value(info),
        descriptor_obj,
    );
}

/// Determines the type encoded in a value type property (e.g. type reflection).
/// Returns std::nullopt if there was an exception, or the decoded type upon
/// success (set to {wasm::WASM_VOID} in case the type could not be properly
/// recognized).
pub unsafe fn get_value_type(
    isolate: *mut Isolate,
    maybe: MaybeDirectHandle<Object>,
    enabled_features: WasmEnabledFeatures,
) -> optional<ValueType> {
    let mut value = DirectHandle::<Object>::new();
    if !maybe.to_handle(&raw mut value) {
        return optional::from_nullopt_t(NULLOPT);
    }
    let mut string = DirectHandle::<String>::new();
    if !Object::to_string_object_direct_handle(isolate, value).to_handle(&raw mut string) {
        return optional::from_nullopt_t(NULLOPT);
    }
    if String::is_equal_to_string_view::<{ EqualityType::WholeString as i32 }>(
        string.arrow().arrow().arrow(),
        basic_string_view::<i8, CharTraitsI8> { __data: c"i32".as_ptr(), __size: 3, _of: std::marker::PhantomData },
    ) {
        return optional::<ValueType>::from_v_independent_value_type(WASM_I32);
    } else if String::is_equal_to_string_view::<{ EqualityType::WholeString as i32 }>(
        string.arrow().arrow().arrow(),
        basic_string_view::<i8, CharTraitsI8> { __data: c"f32".as_ptr(), __size: 3, _of: std::marker::PhantomData },
    ) {
        return optional::<ValueType>::from_v_independent_value_type(WASM_F32);
    } else if String::is_equal_to_string_view::<{ EqualityType::WholeString as i32 }>(
        string.arrow().arrow().arrow(),
        basic_string_view::<i8, CharTraitsI8> { __data: c"i64".as_ptr(), __size: 3, _of: std::marker::PhantomData },
    ) {
        return optional::<ValueType>::from_v_independent_value_type(WASM_I64);
    } else if String::is_equal_to_string_view::<{ EqualityType::WholeString as i32 }>(
        string.arrow().arrow().arrow(),
        basic_string_view::<i8, CharTraitsI8> { __data: c"f64".as_ptr(), __size: 3, _of: std::marker::PhantomData },
    ) {
        return optional::<ValueType>::from_v_independent_value_type(WASM_F64);
    } else if String::is_equal_to_string_view::<{ EqualityType::WholeString as i32 }>(
        string.arrow().arrow().arrow(),
        basic_string_view::<i8, CharTraitsI8> { __data: c"v128".as_ptr(), __size: 4, _of: std::marker::PhantomData },
    ) {
        return optional::<ValueType>::from_v_independent_value_type(WASM_S128);
    } else if String::is_equal_to_string_view::<{ EqualityType::WholeString as i32 }>(
        string.arrow().arrow().arrow(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"externref".as_ptr(),
            __size: 9,
            _of: std::marker::PhantomData,
        },
    ) {
        return optional::<ValueType>::from_v_independent_heap_type(WASM_EXTERN_REF);
    } else if String::is_equal_to_string_view::<{ EqualityType::WholeString as i32 }>(
        string.arrow().arrow().arrow(),
        basic_string_view::<i8, CharTraitsI8> { __data: c"anyfunc".as_ptr(), __size: 7, _of: std::marker::PhantomData },
    ) {
        // The JS api spec uses 'anyfunc' instead of 'funcref'.
        return optional::<ValueType>::from_v_independent_heap_type(WASM_FUNC_REF);
    } else if String::is_equal_to_string_view::<{ EqualityType::WholeString as i32 }>(
        string.arrow().arrow().arrow(),
        basic_string_view::<i8, CharTraitsI8> { __data: c"eqref".as_ptr(), __size: 5, _of: std::marker::PhantomData },
    ) {
        return optional::<ValueType>::from_v_independent_heap_type(WASM_EQ_REF);
    } else if enabled_features.has_stringref()
        && String::is_equal_to_string_view::<{ EqualityType::WholeString as i32 }>(
            string.arrow().arrow().arrow(),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"stringref".as_ptr(),
                __size: 9,
                _of: std::marker::PhantomData,
            },
        )
    {
        return optional::<ValueType>::from_v_independent_heap_type(WASM_STRING_REF);
    } else if String::is_equal_to_string_view::<{ EqualityType::WholeString as i32 }>(
        string.arrow().arrow().arrow(),
        basic_string_view::<i8, CharTraitsI8> { __data: c"anyref".as_ptr(), __size: 6, _of: std::marker::PhantomData },
    ) {
        return optional::<ValueType>::from_v_independent_heap_type(WASM_ANY_REF);
    } else if String::is_equal_to_string_view::<{ EqualityType::WholeString as i32 }>(
        string.arrow().arrow().arrow(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"structref".as_ptr(),
            __size: 9,
            _of: std::marker::PhantomData,
        },
    ) {
        return optional::<ValueType>::from_v_independent_heap_type(WASM_STRUCT_REF);
    } else if String::is_equal_to_string_view::<{ EqualityType::WholeString as i32 }>(
        string.arrow().arrow().arrow(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"arrayref".as_ptr(),
            __size: 8,
            _of: std::marker::PhantomData,
        },
    ) {
        return optional::<ValueType>::from_v_independent_heap_type(WASM_ARRAY_REF);
    } else if String::is_equal_to_string_view::<{ EqualityType::WholeString as i32 }>(
        string.arrow().arrow().arrow(),
        basic_string_view::<i8, CharTraitsI8> { __data: c"i31ref".as_ptr(), __size: 6, _of: std::marker::PhantomData },
    ) {
        return optional::<ValueType>::from_v_independent_heap_type(WASM_I31_REF);
    } else if String::is_equal_to_string_view::<{ EqualityType::WholeString as i32 }>(
        string.arrow().arrow().arrow(),
        basic_string_view::<i8, CharTraitsI8> { __data: c"exnref".as_ptr(), __size: 6, _of: std::marker::PhantomData },
    ) {
        return optional::<ValueType>::from_v_independent_heap_type(WASM_EXN_REF);
    }
    // Unrecognized type.
    optional::<ValueType>::from_v_independent_heap_type(WASM_VOID)
}

pub unsafe fn to_i32(isolate: *mut Isolate, value: DirectHandle<Object>, i32_value: *mut i32) -> bool {
    if !is_undefined_object(value.deref_object()) {
        let mut int32_value = DirectHandle::<Object>::new();
        if !Object::to_int32_direct_handle(isolate, value).to_handle_2::<Object>(&raw mut int32_value) {
            return false;
        }
        *i32_value = number_to_int32(int32_value.deref_object());
    }
    true
}

pub unsafe fn to_i64(isolate: *mut Isolate, value: DirectHandle<Object>, i64_value: *mut isize) -> bool {
    if !is_undefined_object(value.deref_object()) {
        let mut bigint_value = DirectHandle::<BigInt>::new();
        if !BigInt::from_object_direct_handle(isolate, value).to_handle(&raw mut bigint_value) {
            return false;
        }
        *i64_value = BigInt::as_int64(bigint_value.arrow().arrow().arrow(), std::ptr::null_mut::<bool>());
    }
    true
}

pub unsafe fn to_f32(isolate: *mut Isolate, value: DirectHandle<Object>, f32_value: *mut f32) -> bool {
    if !is_undefined_object(value.deref_object()) {
        let mut number_value = DirectHandleHeapNumber::new();
        if !Object::to_number_object_direct_handle(isolate, value).to_handle(&raw mut number_value) {
            return false;
        }
        *f32_value = double_to_float32(Object::number_value(number_value.deref_3()));
    }
    true
}

pub unsafe fn to_f64(isolate: *mut Isolate, value: DirectHandle<Object>, f64_value: *mut f64) -> bool {
    if !is_undefined_object(value.deref_object()) {
        let mut number_value = DirectHandleHeapNumber::new();
        if !Object::to_number_object_direct_handle(isolate, value).to_handle(&raw mut number_value) {
            return false;
        }
        *f64_value = Object::number_value(number_value.deref_3());
    }
    true
}

/// new WebAssembly.Global(descriptor[, value])
pub unsafe fn builtin_impl_web_assembly_global(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    rt::object!(js_api_scope = WasmJSConstructorScope::construct(isolate, c"WebAssembly.Global()".as_ptr()));
    let thrower = WasmJSConstructorScope::thrower(js_api_scope);
    if !check_construct_call(args, thrower, c"WebAssembly.Global".as_ptr()) {
        return WasmJSConstructorScope::assert_exception(js_api_scope);
    }
    let mut descriptor = Handle::<JSReceiver>::new();
    if !try_cast_object_handle::<JSReceiver>(args.at_or_undefined(isolate, 1), &raw mut descriptor) {
        ErrorThrower::type_error(thrower, c"Argument 0 must be a global descriptor".as_ptr(), rt::va!());
        return WasmJSConstructorScope::assert_exception(js_api_scope);
    }
    let enabled_features = WasmEnabledFeatures::from_isolate(isolate);
    // The descriptor's 'mutable'.
    let mut value = DirectHandle::<Object>::new();
    if !JSReceiver::get_property_str(isolate, DirectHandle::<JSReceiver>::from_handle(descriptor), c"mutable".as_ptr())
        .to_handle_direct_handle(&raw mut value)
    {
        return WasmJSConstructorScope::assert_exception(js_api_scope);
    }
    let is_mutable = Object::boolean_value::<Isolate>(value.deref_object(), isolate);
    if is_mutable {
        Isolate::count_usage(isolate, UseCounterFeature::WasmMutableGlobals);
    }
    // The descriptor's type, called 'value'. It is called 'value' because this
    // descriptor is planned to be reused as the global's type for reflection,
    // so calling it 'type' is redundant.
    let maybe = MaybeDirectHandle::<Object>::from_maybe_handle(JSReceiver::get_property_str(
        isolate,
        DirectHandle::<JSReceiver>::from_handle(descriptor),
        c"value".as_ptr(),
    ));
    let mut maybe_type = get_value_type(isolate, maybe, enabled_features);
    if !maybe_type.to_bool() {
        return WasmJSConstructorScope::assert_exception(js_api_scope);
    }
    let type_ = *optional::<ValueType>::deref_mut(&raw mut maybe_type);
    if WASM_VOID.base.eq(type_) {
        ErrorThrower::type_error(
            thrower,
            c"Descriptor property 'value' must be a WebAssembly type".as_ptr(),
            rt::va!(),
        );
        return WasmJSConstructorScope::assert_exception(js_api_scope);
    }
    // Convert value to a WebAssembly value, the default value is 0.
    let value_arg = DirectHandle::<Object>::from_handle(args.at_or_undefined(isolate, 2));
    let mut i32_value: i32 = 0;
    let mut i64_value: isize = 0;
    let mut f32_value: f32 = 0.0;
    let mut f64_value: f64 = 0.0;
    let mut ref_value = DirectHandle::<Object>::new();
    let on = type_.base.kind();
    match on {
        ValueKind::I32 => {
            if !to_i32(isolate, value_arg, &raw mut i32_value) {
                return WasmJSConstructorScope::assert_exception(js_api_scope);
            }
        }
        ValueKind::I64 => {
            if !to_i64(isolate, value_arg, &raw mut i64_value) {
                return WasmJSConstructorScope::assert_exception(js_api_scope);
            }
        }
        ValueKind::F32 => {
            if !to_f32(isolate, value_arg, &raw mut f32_value) {
                return WasmJSConstructorScope::assert_exception(js_api_scope);
            }
        }
        ValueKind::F64 => {
            if !to_f64(isolate, value_arg, &raw mut f64_value) {
                return WasmJSConstructorScope::assert_exception(js_api_scope);
            }
        }
        ValueKind::Ref | ValueKind::RefNull => {
            if on == ValueKind::Ref {
                if args.length() < 3 {
                    ErrorThrower::type_error(
                        thrower,
                        c"Non-defaultable global needs initial value".as_ptr(),
                        rt::va!(),
                    );
                    return WasmJSConstructorScope::assert_exception(js_api_scope);
                }
            }
            // We need the wasm default value {null} over {undefined}.
            if args.length() < 3 {
                ref_value =
                    DirectHandle::<Object>::from_direct_handle_heap_object(default_reference_value(isolate, type_));
            } else {
                let mut error_message = std::ptr::null::<i8>();
                // While the JS API generally allows indexed types, it currently has
                // no way to specify such types in `new WebAssembly.Global(...)`.
                // TODO(14034): Fix this if that changes.
                let canonical_type = CanonicalValueType { base: type_.base };
                if !js_to_wasm_object(isolate, value_arg, canonical_type, &raw mut error_message)
                    .to_handle(&raw mut ref_value)
                {
                    ErrorThrower::type_error(thrower, c"%s".as_ptr(), rt::va!(error_message));
                    return WasmJSConstructorScope::assert_exception(js_api_scope);
                }
            }
        }
        ValueKind::S128 => {
            ErrorThrower::type_error(
                thrower,
                c"A global of type 'v128' cannot be created in JavaScript".as_ptr(),
                rt::va!(),
            );
            return WasmJSConstructorScope::assert_exception(js_api_scope);
        }
        ValueKind::I8 | ValueKind::I16 | ValueKind::F16 | ValueKind::Void | ValueKind::Top | ValueKind::Bottom => {
            unreachable!();
        }
    }
    let mut map = DirectHandle::<Map>::new();
    if !get_derived_map(isolate, args).to_handle(&raw mut map) {
        return WasmJSConstructorScope::assert_exception(js_api_scope);
    }
    let offset: u32 = 0;
    let maybe_global_obj = WasmGlobalObject::make(
        isolate,
        DirectHandle::<WasmTrustedInstanceData>::new(),
        MaybeDirectHandleByteArray::new(),
        type_,
        offset as i32,
        is_mutable,
        MaybeDirectHandle::<Map>::from_direct_handle(map),
    );
    let mut global_obj = DirectHandle::<WasmGlobalObject>::new();
    if !maybe_global_obj.to_handle(&raw mut global_obj) {
        return WasmJSConstructorScope::assert_exception(js_api_scope);
    }
    match type_.base.kind() {
        ValueKind::I32 => {
            WasmGlobalObject::set_i32(global_obj.arrow().arrow().arrow(), i32_value);
        }
        ValueKind::I64 => {
            WasmGlobalObject::set_i64(global_obj.arrow().arrow().arrow(), i64_value);
        }
        ValueKind::F32 => {
            WasmGlobalObject::set_f32(global_obj.arrow().arrow().arrow(), f32_value);
        }
        ValueKind::F64 => {
            WasmGlobalObject::set_f64(global_obj.arrow().arrow().arrow(), f64_value);
        }
        ValueKind::Ref | ValueKind::RefNull => {
            WasmGlobalObject::set_ref(global_obj.arrow().arrow().arrow(), ref_value);
        }
        ValueKind::S128
        | ValueKind::I8
        | ValueKind::I16
        | ValueKind::F16
        | ValueKind::Void
        | ValueKind::Top
        | ValueKind::Bottom => {
            unreachable!();
        }
    }
    TaggedObject::from_tagged_impl(global_obj.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn WebAssemblyGlobal(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // new WebAssembly.Global(descriptor[, value])
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_web_assembly_global(args, isolate).base.ptr()
    }
}

pub unsafe fn get_iterable_length(isolate: *mut Isolate, iterable: DirectHandle<JSReceiver>) -> u32 {
    let mut property = DirectHandle::<Object>::new();
    if !JSReceiver::get_property(
        isolate,
        iterable,
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::length_string(Isolate::factory(
            isolate,
        )
            as *mut FactoryBase<Factory>)),
    )
    .to_handle_direct_handle(&raw mut property)
    {
        return MAX_UINT32;
    }
    let mut length: u32 = 0;
    if Object::to_array_index(property.deref_object(), &raw mut length) {
        return length;
    }
    if is_smi_object(property.deref_object()) {
        return MAX_UINT32;
    }
    let mut length_str = DirectHandle::<String>::new();
    if !Object::to_string_object_direct_handle(isolate, property).to_handle(&raw mut length_str) {
        return MAX_UINT32;
    }
    if !String::as_array_index(length_str.arrow().arrow().arrow(), &raw mut length) {
        return MAX_UINT32;
    }
    length
}

/// WebAssembly.Tag
pub unsafe fn builtin_impl_web_assembly_tag(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    rt::object!(js_api_scope = WasmJSConstructorScope::construct(isolate, c"WebAssembly.Tag()".as_ptr()));
    let thrower = WasmJSConstructorScope::thrower(js_api_scope);
    if !check_construct_call(args, thrower, c"WebAssembly.Tag".as_ptr()) {
        return WasmJSConstructorScope::assert_exception(js_api_scope);
    }
    let mut event_type = Handle::<JSReceiver>::new();
    if !try_cast_object_handle::<JSReceiver>(args.at_or_undefined(isolate, 1), &raw mut event_type) {
        ErrorThrower::type_error(thrower, c"Argument 0 must be a tag type".as_ptr(), rt::va!());
        return WasmJSConstructorScope::assert_exception(js_api_scope);
    }
    let enabled_features = WasmEnabledFeatures::from_isolate(isolate);
    // Load the 'parameters' property of the event type.
    let mut parameters_value = DirectHandle::<Object>::new();
    if !JSReceiver::get_property_str(
        isolate,
        DirectHandle::<JSReceiver>::from_handle(event_type),
        c"parameters".as_ptr(),
    )
    .to_handle_direct_handle(&raw mut parameters_value)
    {
        return WasmJSConstructorScope::assert_exception(js_api_scope);
    }
    let mut parameters = DirectHandle::<JSReceiver>::new();
    if !try_cast_object_direct_handle::<JSReceiver, (), (), (), ()>(parameters_value, &raw mut parameters) {
        ErrorThrower::type_error(thrower, c"Argument 0 must be a tag type with 'parameters'".as_ptr(), rt::va!());
        return WasmJSConstructorScope::assert_exception(js_api_scope);
    }
    let parameters_len = get_iterable_length(isolate, parameters);
    if parameters_len == MAX_UINT32 {
        ErrorThrower::type_error(thrower, c"Argument 0 contains parameters without 'length'".as_ptr(), rt::va!());
        return WasmJSConstructorScope::assert_exception(js_api_scope);
    }
    if parameters_len as usize > V8_MAX_WASM_FUNCTION_PARAMS {
        ErrorThrower::type_error(thrower, c"Argument 0 contains too many parameters".as_ptr(), rt::va!());
        return WasmJSConstructorScope::assert_exception(js_api_scope);
    }
    // Decode the tag type and construct a signature.
    rt::object!(
        param_types =
            VectorValueTypeAllocator::construct_with_x(parameters_len as usize, &WASM_VOID.base.to_value_type())
    );
    for i in 0..parameters_len {
        let type_ = VectorValueTypeAllocator::index(param_types, i as usize);
        let maybe = MaybeDirectHandle::<Object>::from_maybe_handle(JSReceiver::get_element(isolate, parameters, i));
        let mut maybe_type = get_value_type(isolate, maybe, enabled_features);
        if !maybe_type.to_bool() {
            return WasmJSConstructorScope::assert_exception(js_api_scope);
        }
        *type_ = *optional::<ValueType>::deref_mut(&raw mut maybe_type);
        if WASM_VOID.base.eq(*type_) {
            ErrorThrower::type_error(
                thrower,
                c"Argument 0 parameter type at index #%u must be a value type".as_ptr(),
                rt::va!(i),
            );
            return WasmJSConstructorScope::assert_exception(js_api_scope);
        }
    }
    let sig = Signature::<ValueType>::new(0, parameters_len as usize, VectorValueTypeAllocator::data(param_types));
    // Set the tag index to 0. It is only used for debugging purposes, and has no
    // meaningful value when declared outside of a wasm module.
    let tag = WasmExceptionTag::make(isolate, 0);
    let type_index =
        TypeCanonicalizer::add_recursive_group(WasmEngine::type_canonicalizer(get_wasm_engine()), &raw const sig);
    let mut map = DirectHandle::<Map>::new();
    if !get_derived_map(isolate, args).to_handle(&raw mut map) {
        return WasmJSConstructorScope::assert_exception(js_api_scope);
    }
    TaggedObject::from_tagged_impl(
        WasmTagObject::make(
            isolate,
            &raw const sig,
            type_index,
            DirectHandle::<HeapObject>::from_direct_handle_wasm_exception_tag(tag),
            DirectHandle::<WasmTrustedInstanceData>::new(),
            MaybeDirectHandle::<Map>::from_direct_handle(map),
        )
        .deref()
        .base
        .base,
    )
}

impl CppBuiltin {
    pub unsafe fn WebAssemblyTag(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // WebAssembly.Tag
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_web_assembly_tag(args, isolate).base.ptr()
    }
}

pub unsafe fn encode_exception_values(
    isolate: *mut Isolate,
    signature: *const CanonicalSig,
    tag_object: DirectHandle<WasmTagObject>,
    arg: DirectHandle<Object>,
    thrower: *mut ErrorThrower,
    values_out: DirectHandle<fixed_array::FixedArray>,
) -> bool {
    let mut index: u32 = 0;
    let mut values = DirectHandle::<JSReceiver>::new();
    if !try_cast_object_direct_handle::<JSReceiver, (), (), (), ()>(arg, &raw mut values) {
        ErrorThrower::type_error(thrower, c"Exception values must be an iterable object".as_ptr(), rt::va!());
        return false;
    }
    let length = get_iterable_length(isolate, values);
    if length == MAX_UINT32 {
        ErrorThrower::type_error(thrower, c"Exception values argument has no length".as_ptr(), rt::va!());
        return false;
    }
    if length as usize
        != Signature::<CanonicalValueType>::parameter_count(signature as *const Signature<CanonicalValueType>)
    {
        ErrorThrower::type_error(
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
        const { assert!(V8_MAX_WASM_FUNCTION_PARAMS <= MAX_UINT32 as usize) };
        let mut value = DirectHandle::<Object>::new();
        if !JSReceiver::get_element(isolate, values, param_idx as u32).to_handle_direct_handle(&raw mut value) {
            return false;
        }
        let type_ =
            Signature::<CanonicalValueType>::get_param(signature as *const Signature<CanonicalValueType>, param_idx);
        match type_.base.kind() {
            ValueKind::I32 => {
                let mut i32_: i32 = 0;
                if !to_i32(isolate, value, &raw mut i32_) {
                    return false;
                }
                encode_i32_exception_value(values_out, &raw mut index, i32_ as u32);
            }
            ValueKind::I64 => {
                let mut i64_: isize = 0;
                if !to_i64(isolate, value, &raw mut i64_) {
                    return false;
                }
                encode_i64_exception_value(values_out, &raw mut index, i64_ as usize);
            }
            ValueKind::F32 => {
                let mut f32_: f32 = 0.0;
                if !to_f32(isolate, value, &raw mut f32_) {
                    return false;
                }
                let mut i32_ = bit_cast::<f32, i32>(&raw const f32_);
                encode_i32_exception_value(values_out, &raw mut index, i32_ as u32);
            }
            ValueKind::F64 => {
                let mut f64_: f64 = 0.0;
                if !to_f64(isolate, value, &raw mut f64_) {
                    return false;
                }
                let mut i64_ = bit_cast::<f64, isize>(&raw const f64_);
                encode_i64_exception_value(values_out, &raw mut index, i64_ as usize);
            }
            ValueKind::Ref | ValueKind::RefNull => {
                let mut error_message = std::ptr::null::<i8>();
                if !js_to_wasm_object(isolate, value, type_, &raw mut error_message).to_handle(&raw mut value) {
                    ErrorThrower::type_error(thrower, c"%s".as_ptr(), rt::va!(error_message));
                    return false;
                }
                <TaggedArrayBase<fixed_array::FixedArray, Object>>::set_value(
                    values_out.arrow().arrow().arrow() as *mut TaggedArrayBase<fixed_array::FixedArray, Object>,
                    {
                        let v = index;
                        index = v.wrapping_add(1);
                        v
                    },
                    value.deref_object(),
                    DEFAULT_MODE,
                );
            }
            ValueKind::S128 => {
                ErrorThrower::type_error(thrower, c"Invalid type v128".as_ptr(), rt::va!());
                return false;
            }
            ValueKind::I8 | ValueKind::I16 | ValueKind::F16 | ValueKind::Void | ValueKind::Top | ValueKind::Bottom => {
                unreachable!();
            }
        }
        param_idx += 1;
    }
    true
}

/// WebAssembly.Exception
pub unsafe fn builtin_impl_web_assembly_exception(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    rt::object!(js_api_scope = WasmJSConstructorScope::construct(isolate, c"WebAssembly.Exception()".as_ptr()));
    let thrower = WasmJSConstructorScope::thrower(js_api_scope);
    if !check_construct_call(args, thrower, c"WebAssembly.Exception".as_ptr()) {
        return WasmJSConstructorScope::assert_exception(js_api_scope);
    }
    let arg0 = DirectHandle::<Object>::from_handle(args.at_or_undefined(isolate, 1));
    if !is_wasm_tag_object(arg0.deref_object()) {
        ErrorThrower::type_error(thrower, c"Argument 0 must be a WebAssembly tag".as_ptr(), rt::va!());
        return WasmJSConstructorScope::assert_exception(js_api_scope);
    }
    let tag_object = cast::<DirectHandle<Object>, DirectHandle<WasmTagObject>, WasmTagObject, Object>(arg0);
    let tag = DirectHandle::<WasmExceptionTag>::with_object(
        cast::<TaggedHeapObject, Tagged<WasmExceptionTag>, WasmExceptionTag, HeapObject>(WasmTagObject::tag(
            tag_object.arrow().arrow().arrow(),
        )),
        isolate,
    );
    let js_tag = cast::<Tagged<JSObject>, Tagged<WasmTagObject>, WasmTagObject, JSObject>(
        contexts::Context::wasm_js_tag(Isolate::context(isolate).arrow()),
    );
    if tag.deref().base.base.eq(WasmTagObject::tag(js_tag.arrow()).base) {
        ErrorThrower::type_error(thrower, c"Argument 0 cannot be WebAssembly.JSTag".as_ptr(), rt::va!());
        return WasmJSConstructorScope::assert_exception(js_api_scope);
    }
    let sig = TypeCanonicalizer::lookup_function_signature(
        get_type_canonicalizer(),
        CanonicalTypeIndex {
            base: TypeIndex { index: WasmTagObject::canonical_type_index(tag_object.arrow().arrow().arrow()) as u32 },
        },
    );
    if Signature::<CanonicalValueType>::return_count(sig as *const Signature<CanonicalValueType>) != 0 {
        ErrorThrower::type_error(
            thrower,
            c"Invalid WebAssembly tag (return values not permitted in Exception tag)".as_ptr(),
            rt::va!(),
        );
        return WasmJSConstructorScope::assert_exception(js_api_scope);
    }
    let size = WasmExceptionPackage::get_encoded_size(sig);
    let values = DirectHandle::<fixed_array::FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        size,
        AllocationType::Young,
        AllocationHint::new(),
    ));
    let arg1 = DirectHandle::<Object>::from_handle(args.at_or_undefined(isolate, 2));
    if !encode_exception_values(isolate, sig, tag_object, arg1, thrower, values) {
        return WasmJSConstructorScope::assert_exception(js_api_scope);
    }
    // Third argument: optional ExceptionOption ({traceStack: <bool>}).
    let arg2 = DirectHandle::<Object>::from_handle(args.at_or_undefined(isolate, 3));
    if !is_null_or_undefined(arg2.deref_object()) && !is_js_receiver(arg2.deref_object()) {
        ErrorThrower::type_error(thrower, c"Argument 2 is not an object".as_ptr(), rt::va!());
        return WasmJSConstructorScope::assert_exception(js_api_scope);
    }
    let mut trace_stack = false;
    let mut trace_stack_obj = DirectHandle::<JSReceiver>::new();
    if try_cast_object_direct_handle::<JSReceiver, (), (), (), ()>(arg2, &raw mut trace_stack_obj) {
        let mut trace_stack_value = DirectHandle::<Object>::new();
        if !JSReceiver::get_property_str(isolate, trace_stack_obj, c"traceStack".as_ptr())
            .to_handle_direct_handle(&raw mut trace_stack_value)
        {
            return WasmJSConstructorScope::assert_exception(js_api_scope);
        }
        trace_stack = Object::boolean_value::<Isolate>(trace_stack_value.deref_object(), isolate);
    }
    let mut map = DirectHandle::<Map>::new();
    if !get_derived_map(isolate, args).to_handle(&raw mut map) {
        return WasmJSConstructorScope::assert_exception(js_api_scope);
    }
    let runtime_exception =
        WasmExceptionPackage::make_fixed_array(isolate, tag, values, MaybeDirectHandle::<Map>::from_direct_handle(map));
    if trace_stack {
        // Skip frames up to and including `new.target` (to exclude the
        // WebAssembly.Exception constructor and any subclass constructors), or
        // just the top builtin frame if `new.target` is not a JSFunction (e.g. a
        // Proxy).
        let caller = Handle::<Object>::from_handle::<HeapObject>(args.new_target());
        let mode: FrameSkipMode = if is_js_function(caller.deref_object()) {
            FrameSkipMode::SKIP_UNTIL_SEEN
        } else {
            FrameSkipMode::SKIP_FIRST
        };
        let mut capture_result = DirectHandle::<Object>::new();
        if !ErrorUtils::capture_stack_trace(
            isolate,
            DirectHandle::<JSObject>::from_direct_handle_wasm_exception_package(runtime_exception),
            mode,
            caller,
        )
        .to_handle_direct_handle(&raw mut capture_result)
        {
            return WasmJSConstructorScope::assert_exception(js_api_scope);
        }
    }
    TaggedObject::from_tagged_impl(runtime_exception.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn WebAssemblyException(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // WebAssembly.Exception
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_web_assembly_exception(args, isolate).base.ptr()
    }
}

/// WebAssembly.promising(Function) -> Function
pub unsafe fn web_assembly_promising(info: *const FunctionCallbackInfo<Value>) {
    rt::object!(js_api_scope = WasmJSApiScope::construct(info, c"WebAssembly.promising()".as_ptr()));
    let pair { first: isolate, second: thrower } = WasmJSApiScope::isolate_and_thrower(js_api_scope);
    Isolate::count_usage(isolate, UseCounterFeature::WasmJavaScriptPromiseIntegration);
    let arg0 = Utils::open_direct_handle_data(
        Local::<Value>::deref(&FunctionCallbackInfo::<Value>::index(info, 0)) as *const Data
    );
    if !is_callable(arg0.deref_object()) {
        ErrorThrower::type_error(thrower, c"Argument 0 must be a function".as_ptr(), rt::va!());
        return;
    }
    let callable = cast::<DirectHandle<Object>, DirectHandle<JSReceiver>, JSReceiver, Object>(arg0);
    if !WasmExportedFunction::is_wasm_exported_function(TaggedObject::from_tagged_impl(callable.deref().base.base)) {
        ErrorThrower::type_error(thrower, c"Argument 0 must be a WebAssembly exported function".as_ptr(), rt::va!());
        return;
    }
    let wasm_exported_function =
        cast::<Tagged<JSReceiver>, Tagged<WasmExportedFunction>, WasmExportedFunction, JSReceiver>(callable.deref());
    let data = DirectHandle::<WasmExportedFunctionData>::with_object(
        SharedFunctionInfo::wasm_exported_function_data(
            JSFunction::shared(wasm_exported_function.arrow() as *const JSFunction).arrow(),
        ),
        isolate,
    );
    let result = new_promising_wasm_function(isolate, data);
    ReturnValue::<Value>::set_local::<v8_object::Object>(
        &mut FunctionCallbackInfo::<Value>::get_return_value(info),
        Utils::to_local_js_object(cast::<DirectHandle<JSFunction>, DirectHandle<JSObject>, JSObject, JSFunction>(
            result,
        )),
    );
}

/// WebAssembly.Suspending(Function) -> Suspending
pub unsafe fn builtin_impl_web_assembly_suspending(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    rt::object!(js_api_scope = WasmJSConstructorScope::construct(isolate, c"WebAssembly.Suspending()".as_ptr()));
    let thrower = WasmJSConstructorScope::thrower(js_api_scope);
    Isolate::count_usage(isolate, UseCounterFeature::WasmJavaScriptPromiseIntegration);
    if !check_construct_call(args, thrower, c"WebAssembly.Suspending".as_ptr()) {
        return WasmJSConstructorScope::assert_exception(js_api_scope);
    }
    let arg0 = DirectHandle::<Object>::from_handle(args.at_or_undefined(isolate, 1));
    if !is_callable(arg0.deref_object()) {
        ErrorThrower::type_error(thrower, c"Argument 0 must be a function".as_ptr(), rt::va!());
        return WasmJSConstructorScope::assert_exception(js_api_scope);
    }
    let callable = cast::<DirectHandle<Object>, DirectHandle<JSReceiver>, JSReceiver, Object>(arg0);
    if WasmExportedFunction::is_wasm_exported_function(TaggedObject::from_tagged_impl(callable.deref().base.base)) {
        ErrorThrower::type_error(thrower, c"Argument 0 must not be a WebAssembly function".as_ptr(), rt::va!());
        return WasmJSConstructorScope::assert_exception(js_api_scope);
    }
    let mut map = DirectHandle::<Map>::new();
    if !get_derived_map(isolate, args).to_handle(&raw mut map) {
        return WasmJSConstructorScope::assert_exception(js_api_scope);
    }
    TaggedObject::from_tagged_impl(
        WasmSuspendingObject::make(isolate, callable, MaybeDirectHandle::<Map>::from_direct_handle(map))
            .deref()
            .base
            .base,
    )
}

impl CppBuiltin {
    pub unsafe fn WebAssemblySuspending(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // WebAssembly.Suspending(Function) -> Suspending
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_web_assembly_suspending(args, isolate).base.ptr()
    }
}

pub static NAME_WASM_GLOBAL_OBJECT: rt::Const<*const i8> = rt::Const::new(c"WebAssembly.Global".as_ptr());

pub static NAME_WASM_MEMORY_OBJECT: rt::Const<*const i8> = rt::Const::new(c"WebAssembly.Memory".as_ptr());

pub static NAME_WASM_INSTANCE_OBJECT: rt::Const<*const i8> = rt::Const::new(c"WebAssembly.Instance".as_ptr());

pub static NAME_WASM_TABLE_OBJECT: rt::Const<*const i8> = rt::Const::new(c"WebAssembly.Table".as_ptr());

pub static NAME_WASM_EXCEPTION_PACKAGE: rt::Const<*const i8> = rt::Const::new(c"WebAssembly.Exception".as_ptr());

pub unsafe fn web_assembly_instance_get_exports_impl(info: *const FunctionCallbackInfo<Value>) {
    rt::object!(js_api_scope = WasmJSApiScope::construct(info, c"WebAssembly.Instance.exports()".as_ptr()));
    let pair { first: isolate, second: thrower } = WasmJSApiScope::isolate_and_thrower(js_api_scope);
    let this_arg = DirectHandle::<Object>::from_direct_handle_js_receiver(Utils::open_direct_handle_object(Local::<
        v8_object::Object,
    >::deref(
        &FunctionCallbackInfo::<Value>::this_(info),
    )));
    if !is_wasm_instance_object(this_arg.deref_object()) {
        ErrorThrower::type_error(thrower, c"Receiver is not a %s".as_ptr(), rt::va!(*NAME_WASM_INSTANCE_OBJECT.p()));
        return;
    }
    let receiver = cast::<DirectHandle<Object>, DirectHandle<WasmInstanceObject>, WasmInstanceObject, Object>(this_arg);
    let exports_object = DirectHandle::<JSObject>::with_object(
        cast::<Tagged<JSObject>, Tagged<JSObject>, JSObject, JSObject>(WasmInstanceObject::exports_object(
            receiver.arrow().arrow().arrow(),
        )),
        isolate,
    );
    ReturnValue::<Value>::set_local::<v8_object::Object>(
        &mut FunctionCallbackInfo::<Value>::get_return_value(info),
        Utils::to_local_js_object(exports_object),
    );
}

pub unsafe fn web_assembly_table_get_length_impl(info: *const FunctionCallbackInfo<Value>) {
    rt::object!(js_api_scope = WasmJSApiScope::construct(info, c"WebAssembly.Table.length()".as_ptr()));
    let pair { first: isolate, second: thrower } = WasmJSApiScope::isolate_and_thrower(js_api_scope);
    let this_arg = DirectHandle::<Object>::from_direct_handle_js_receiver(Utils::open_direct_handle_object(Local::<
        v8_object::Object,
    >::deref(
        &FunctionCallbackInfo::<Value>::this_(info),
    )));
    if !is_wasm_table_object(this_arg.deref_object()) {
        ErrorThrower::type_error(thrower, c"Receiver is not a %s".as_ptr(), rt::va!(*NAME_WASM_TABLE_OBJECT.p()));
        return;
    }
    let receiver = cast::<DirectHandle<Object>, DirectHandle<WasmTableObject>, WasmTableObject, Object>(this_arg);
    let length = WasmTableObject::current_length(receiver.arrow().arrow().arrow());
    ReturnValue::<Value>::set_local::<Value>(
        &mut FunctionCallbackInfo::<Value>::get_return_value(info),
        Utils::to_local_object(address_value_from_unsigned(
            isolate,
            WasmTableObject::address_type(receiver.arrow().arrow().arrow()),
            length as u32,
        )),
    );
}

/// WebAssembly.Table.grow(num, init_value = null) -> num
pub unsafe fn web_assembly_table_grow_impl(info: *const FunctionCallbackInfo<Value>) {
    rt::object!(js_api_scope = WasmJSApiScope::construct(info, c"WebAssembly.Table.grow()".as_ptr()));
    let pair { first: isolate, second: thrower } = WasmJSApiScope::isolate_and_thrower(js_api_scope);
    let this_arg = DirectHandle::<Object>::from_direct_handle_js_receiver(Utils::open_direct_handle_object(Local::<
        v8_object::Object,
    >::deref(
        &FunctionCallbackInfo::<Value>::this_(info),
    )));
    if !is_wasm_table_object(this_arg.deref_object()) {
        ErrorThrower::type_error(thrower, c"Receiver is not a %s".as_ptr(), rt::va!(*NAME_WASM_TABLE_OBJECT.p()));
        return;
    }
    let receiver = cast::<DirectHandle<Object>, DirectHandle<WasmTableObject>, WasmTableObject, Object>(this_arg);
    let mut maybe_grow_by = address_value_to_u64(
        isolate,
        thrower,
        Utils::open_direct_handle_data(
            Local::<Value>::deref(&FunctionCallbackInfo::<Value>::index(info, 0)) as *const Data
        ),
        c"Argument 0".as_ptr(),
        WasmTableObject::address_type(receiver.arrow().arrow().arrow()),
    );
    if !maybe_grow_by.to_bool() {
        return;
    }
    let grow_by = *optional::<usize>::deref_mut(&raw mut maybe_grow_by);
    let mut init_value: DirectHandle<Object>;
    if FunctionCallbackInfo::<Value>::length(info) >= 2 {
        init_value = Utils::open_direct_handle_data(Local::<Value>::deref(&FunctionCallbackInfo::<Value>::index(
            info, 1,
        )) as *const Data);
        let mut error_message = std::ptr::null::<i8>();
        if !WasmTableObject::js_to_wasm_element(isolate, receiver, init_value, &raw mut error_message)
            .to_handle(&raw mut init_value)
        {
            ErrorThrower::type_error(thrower, c"Argument 1 is invalid: %s".as_ptr(), rt::va!(error_message));
            return;
        }
    } else if WasmTableObject::unsafe_type(receiver.arrow().arrow().arrow()).base.is_non_nullable() {
        ErrorThrower::type_error(
            thrower,
            c"Argument 1 must be specified for non-nullable element type".as_ptr(),
            rt::va!(),
        );
        return;
    } else {
        init_value = DirectHandle::<Object>::from_direct_handle_heap_object(default_reference_value(
            isolate,
            WasmTableObject::unsafe_type(receiver.arrow().arrow().arrow()),
        ));
    }
    const { assert!(V8_MAX_WASM_TABLE_SIZE <= MAX_UINT32 as usize) };
    let dispatch_table = DirectHandle::<WasmDispatchTable>::with_object(
        WasmTableObject::trusted_dispatch_table(
            receiver.arrow().arrow().arrow(),
            IsolateForSandbox::new::<Isolate>(isolate),
        ),
        isolate,
    );
    let old_size: i32 = if grow_by > max_table_size() as usize {
        -1
    } else {
        WasmTableObject::grow(isolate, receiver, dispatch_table, grow_by as u32, init_value)
    };
    if old_size < 0 {
        ErrorThrower::range_error(thrower, c"failed to grow table by %lu".as_ptr(), rt::va!(grow_by));
        return;
    }
    ReturnValue::<Value>::set_local::<Value>(
        &mut FunctionCallbackInfo::<Value>::get_return_value(info),
        Utils::to_local_object(address_value_from_unsigned(
            isolate,
            WasmTableObject::address_type(receiver.arrow().arrow().arrow()),
            old_size as u32,
        )),
    );
}

pub unsafe fn wasm_object_to_js_return_value(
    return_value: *mut ReturnValue<Value>,
    value: DirectHandle<Object>,
    unsafe_type: ValueTypeBase,
    isolate: *mut Isolate,
    thrower: *mut ErrorThrower,
) -> bool {
    if unsafe_type.is_abstract_ref() {
        match unsafe_type.generic_kind() {
            generic_kind::STRING_VIEW_ITER
            | generic_kind::STRING_VIEW_WTF8
            | generic_kind::STRING_VIEW_WTF16
            | generic_kind::EXN
            | generic_kind::NO_EXN
            | generic_kind::CONT
            | generic_kind::NO_CONT
            | generic_kind::WAITQUEUE
            | generic_kind::NO_WAITQUEUE => {
                {
                    rt::temp!(t, basic_string<i8>);
                    ErrorThrower::type_error(
                        thrower,
                        c"invalid type %s".as_ptr(),
                        rt::va!(<basic_string<i8>>::c_str({
                            ValueTypeBase::name(t.p(), &raw const unsafe_type);
                            t.live()
                        })),
                    );
                }
                return false;
            }
            _ => {}
        }
    } else if unsafe_type.has_index() && matches!(unsafe_type.ref_type_kind(), RefTypeKind::Cont) {
        {
            rt::temp!(t, basic_string<i8>);
            ErrorThrower::type_error(
                thrower,
                c"invalid type %s".as_ptr(),
                rt::va!(<basic_string<i8>>::c_str({
                    ValueTypeBase::name(t.p(), &raw const unsafe_type);
                    t.live()
                })),
            );
        }
        return false;
    }
    ReturnValue::<Value>::set_local::<Value>(
        return_value,
        Utils::to_local_object(wasm_to_js_object(isolate, value, UnshareStringsMode::UnshareStrings)),
    );
    true
}

/// WebAssembly.Table.get(num) -> any
pub unsafe fn web_assembly_table_get_impl(info: *const FunctionCallbackInfo<Value>) {
    rt::object!(js_api_scope = WasmJSApiScope::construct(info, c"WebAssembly.Table.get()".as_ptr()));
    let pair { first: isolate, second: thrower } = WasmJSApiScope::isolate_and_thrower(js_api_scope);
    let this_arg = DirectHandle::<Object>::from_direct_handle_js_receiver(Utils::open_direct_handle_object(Local::<
        v8_object::Object,
    >::deref(
        &FunctionCallbackInfo::<Value>::this_(info),
    )));
    if !is_wasm_table_object(this_arg.deref_object()) {
        ErrorThrower::type_error(thrower, c"Receiver is not a %s".as_ptr(), rt::va!(*NAME_WASM_TABLE_OBJECT.p()));
        return;
    }
    let receiver = cast::<DirectHandle<Object>, DirectHandle<WasmTableObject>, WasmTableObject, Object>(this_arg);
    let mut maybe_address = address_value_to_u64(
        isolate,
        thrower,
        Utils::open_direct_handle_data(
            Local::<Value>::deref(&FunctionCallbackInfo::<Value>::index(info, 0)) as *const Data
        ),
        c"Argument 0".as_ptr(),
        WasmTableObject::address_type(receiver.arrow().arrow().arrow()),
    );
    if !maybe_address.to_bool() {
        return;
    }
    let address = *optional::<usize>::deref_mut(&raw mut maybe_address);
    if address > MAX_UINT32 as usize || !WasmTableObject::is_in_bounds(receiver.arrow().arrow().arrow(), address as u32)
    {
        {
            let mut t_3 = rt::room!(ValueType);
            rt::temp!(t_2, basic_string<i8>);
            ErrorThrower::range_error(
                thrower,
                c"invalid address %lu in %s table of size %d".as_ptr(),
                rt::va!(
                    address,
                    <basic_string<i8>>::c_str({
                        ValueTypeBase::name(t_2.p(), {
                            t_3 = WasmTableObject::unsafe_type(receiver.arrow().arrow().arrow());
                            &raw const t_3.base
                        });
                        t_2.live()
                    }),
                    WasmTableObject::current_length(receiver.arrow().arrow().arrow())
                ),
            );
        }
        return;
    }
    let result = WasmTableObject::get(isolate, receiver, address as u32);
    let mut return_value = FunctionCallbackInfo::<Value>::get_return_value(info);
    if !wasm_object_to_js_return_value(
        &raw mut return_value,
        result,
        WasmTableObject::unsafe_type(receiver.arrow().arrow().arrow()).base,
        isolate,
        thrower,
    ) {}
}

/// WebAssembly.Table.set(num, any)
pub unsafe fn web_assembly_table_set_impl(info: *const FunctionCallbackInfo<Value>) {
    rt::object!(js_api_scope = WasmJSApiScope::construct(info, c"WebAssembly.Table.set()".as_ptr()));
    let pair { first: isolate, second: thrower } = WasmJSApiScope::isolate_and_thrower(js_api_scope);
    let this_arg = DirectHandle::<Object>::from_direct_handle_js_receiver(Utils::open_direct_handle_object(Local::<
        v8_object::Object,
    >::deref(
        &FunctionCallbackInfo::<Value>::this_(info),
    )));
    if !is_wasm_table_object(this_arg.deref_object()) {
        ErrorThrower::type_error(thrower, c"Receiver is not a %s".as_ptr(), rt::va!(*NAME_WASM_TABLE_OBJECT.p()));
        return;
    }
    let table_object = cast::<DirectHandle<Object>, DirectHandle<WasmTableObject>, WasmTableObject, Object>(this_arg);
    let mut maybe_address = address_value_to_u64(
        isolate,
        thrower,
        Utils::open_direct_handle_data(
            Local::<Value>::deref(&FunctionCallbackInfo::<Value>::index(info, 0)) as *const Data
        ),
        c"Argument 0".as_ptr(),
        WasmTableObject::address_type(table_object.arrow().arrow().arrow()),
    );
    if !maybe_address.to_bool() {
        return;
    }
    let address = *optional::<usize>::deref_mut(&raw mut maybe_address);
    if address > MAX_UINT32 as usize
        || !WasmTableObject::is_in_bounds(table_object.arrow().arrow().arrow(), address as u32)
    {
        {
            let mut t_3 = rt::room!(ValueType);
            rt::temp!(t_2, basic_string<i8>);
            ErrorThrower::range_error(
                thrower,
                c"invalid address %lu in %s table of size %d".as_ptr(),
                rt::va!(
                    address,
                    <basic_string<i8>>::c_str({
                        ValueTypeBase::name(t_2.p(), {
                            t_3 = WasmTableObject::unsafe_type(table_object.arrow().arrow().arrow());
                            &raw const t_3.base
                        });
                        t_2.live()
                    }),
                    WasmTableObject::current_length(table_object.arrow().arrow().arrow())
                ),
            );
        }
        return;
    }
    let mut element: DirectHandle<Object>;
    if FunctionCallbackInfo::<Value>::length(info) >= 2 {
        element = Utils::open_direct_handle_data(
            Local::<Value>::deref(&FunctionCallbackInfo::<Value>::index(info, 1)) as *const Data
        );
        let mut error_message = std::ptr::null::<i8>();
        if !WasmTableObject::js_to_wasm_element(isolate, table_object, element, &raw mut error_message)
            .to_handle(&raw mut element)
        {
            ErrorThrower::type_error(thrower, c"Argument 1 is invalid for table: %s".as_ptr(), rt::va!(error_message));
            return;
        }
    } else if WasmTableObject::unsafe_type(table_object.arrow().arrow().arrow()).base.is_defaultable() {
        element = DirectHandle::<Object>::from_direct_handle_heap_object(default_reference_value(
            isolate,
            WasmTableObject::unsafe_type(table_object.arrow().arrow().arrow()),
        ));
    } else {
        {
            let mut t_2 = rt::room!(ValueType);
            rt::temp!(t_3, basic_string<i8>);
            ErrorThrower::type_error(
                thrower,
                c"Table of non-defaultable type %s needs explicit element".as_ptr(),
                rt::va!(<basic_string<i8>>::c_str({
                    ValueTypeBase::name(t_3.p(), {
                        t_2 = WasmTableObject::unsafe_type(table_object.arrow().arrow().arrow());
                        &raw const t_2.base
                    });
                    t_3.live()
                })),
            );
        }
        return;
    }
    let dispatch_table = DirectHandle::<WasmDispatchTable>::with_object(
        WasmTableObject::trusted_dispatch_table(
            table_object.arrow().arrow().arrow(),
            IsolateForSandbox::new::<Isolate>(isolate),
        ),
        isolate,
    );
    WasmTableObject::set(isolate, table_object, dispatch_table, address as u32, element);
}

/// WebAssembly.MemoryMapDescriptor.map()
pub unsafe fn web_assembly_memory_map_descriptor_map_impl(info: *const FunctionCallbackInfo<Value>) {
    check_3!((*V8_FLAGS.p()).wasm_memory_control, c"v8_flags.wasm_memory_control");
    rt::object!(js_api_scope = WasmJSApiScope::construct(info, c"WebAssembly.MemoryMapDescriptor.map()".as_ptr()));
    let (isolate, i_isolate, thrower) = WasmJSApiScope::isolates_and_thrower(js_api_scope).parts();
    let descriptor = v8_object::Object::unwrap::<WasmMemoryMapDescriptor, 28418>(
        isolate,
        &FunctionCallbackInfo::<Value>::this_(info),
    );
    if descriptor.is_null() {
        ErrorThrower::type_error(
            thrower,
            c"Incompatible receiver, expected WebAssembly.MemoryMapDescriptor".as_ptr(),
            rt::va!(),
        );
        return;
    }
    let memory_param = Utils::open_direct_handle_data(Local::<Value>::deref(&FunctionCallbackInfo::<Value>::index(
        info, 0,
    )) as *const Data);
    if !is_wasm_memory_object(memory_param.deref_object()) {
        ErrorThrower::type_error(thrower, c"Parameter is not a WebAssembly.Memory".as_ptr(), rt::va!());
        return;
    }
    let memory = cast::<DirectHandle<Object>, DirectHandle<WasmMemoryObject>, WasmMemoryObject, Object>(memory_param);
    let mut offset = enforce_uint32(
        c"Argument 1".as_ptr(),
        Utils::open_direct_handle_data(
            Local::<Value>::deref(&FunctionCallbackInfo::<Value>::index(info, 1)) as *const Data
        ),
        i_isolate,
        thrower,
    );
    if !offset.base.base.base.base.base.has_value() {
        return;
    }
    let mapped_size = WasmMemoryMapDescriptor::map(
        descriptor,
        isolate,
        memory,
        *optional::<u32>::value_mut(&raw mut offset) as usize,
    );
    if mapped_size == 0 {
        ErrorThrower::runtime_error(
            thrower,
            c"Failed to map the MemoryMapDescriptor to WebAssembly memory.".as_ptr(),
            rt::va!(),
        );
        return;
    }
    ReturnValue::<Value>::set_isize(&mut FunctionCallbackInfo::<Value>::get_return_value(info), mapped_size as isize);
}

/// WebAssembly.MemoryMapDescriptor.unmap()
pub unsafe fn web_assembly_memory_map_descriptor_unmap_impl(info: *const FunctionCallbackInfo<Value>) {
    check_3!((*V8_FLAGS.p()).wasm_memory_control, c"v8_flags.wasm_memory_control");
    rt::object!(js_api_scope = WasmJSApiScope::construct(info, c"WebAssembly.MemoryMapDescriptor.unmap()".as_ptr()));
    let (isolate, _, thrower) = WasmJSApiScope::isolates_and_thrower(js_api_scope).parts();
    let descriptor = v8_object::Object::unwrap::<WasmMemoryMapDescriptor, 28418>(
        isolate,
        &FunctionCallbackInfo::<Value>::this_(info),
    );
    if descriptor.is_null() {
        ErrorThrower::type_error(
            thrower,
            c"Incompatible receiver, expected WebAssembly.MemoryMapDescriptor".as_ptr(),
            rt::va!(),
        );
        return;
    }
    if !WasmMemoryMapDescriptor::unmap(descriptor, isolate) {
        ErrorThrower::range_error(thrower, c"Failed to unmap the MemoryMapDescriptor.".as_ptr(), rt::va!());
    }
}

/// WebAssembly.Memory.grow(num) -> num
pub unsafe fn web_assembly_memory_grow_impl(info: *const FunctionCallbackInfo<Value>) {
    rt::object!(js_api_scope = WasmJSApiScope::construct(info, c"WebAssembly.Memory.grow()".as_ptr()));
    let pair { first: isolate, second: thrower } = WasmJSApiScope::isolate_and_thrower(js_api_scope);
    let this_arg = DirectHandle::<Object>::from_direct_handle_js_receiver(Utils::open_direct_handle_object(Local::<
        v8_object::Object,
    >::deref(
        &FunctionCallbackInfo::<Value>::this_(info),
    )));
    if !is_wasm_memory_object(this_arg.deref_object()) {
        ErrorThrower::type_error(thrower, c"Receiver is not a %s".as_ptr(), rt::va!(*NAME_WASM_MEMORY_OBJECT.p()));
        return;
    }
    let receiver = cast::<DirectHandle<Object>, DirectHandle<WasmMemoryObject>, WasmMemoryObject, Object>(this_arg);
    let mut maybe_delta_pages = address_value_to_u64(
        isolate,
        thrower,
        Utils::open_direct_handle_data(
            Local::<Value>::deref(&FunctionCallbackInfo::<Value>::index(info, 0)) as *const Data
        ),
        c"Argument 0".as_ptr(),
        WasmMemoryObject::address_type(receiver.arrow().arrow().arrow()),
    );
    if !maybe_delta_pages.to_bool() {
        return;
    }
    let delta_pages = *optional::<usize>::deref_mut(&raw mut maybe_delta_pages);
    rt::scoped!(
        CppGCManagedPtr<BackingStore>,
        backing_store = WasmMemoryObject::backing_store(receiver.arrow().arrow().arrow())
    );
    let old_pages =
        BackingStore::byte_length(CppGCManagedPtr::<BackingStore>::arrow(&raw mut backing_store), MEMORY_ORDER_SEQ_CST)
            / WASM_PAGE_SIZE;
    let max_pages = WasmMemoryObject::maximum_pages(receiver.arrow().arrow().arrow()) as usize;
    if delta_pages > max_pages.wrapping_sub(old_pages) {
        ErrorThrower::range_error(thrower, c"Maximum memory size exceeded".as_ptr(), rt::va!());
        return;
    }
    let ret_: i32 = if delta_pages > V8_MAX_WASM_MEMORY64_PAGES.wrapping_sub(old_pages) {
        -1
    } else {
        const { assert!(V8_MAX_WASM_MEMORY64_PAGES <= MAX_UINT32 as usize) };
        WasmMemoryObject::grow(isolate, receiver, delta_pages as u32, GrowMode::GrowBy)
    };
    if ret_ == -1 {
        ErrorThrower::range_error(thrower, c"Unable to grow instance memory".as_ptr(), rt::va!());
        return;
    }
    ReturnValue::<Value>::set_local::<Value>(
        &mut FunctionCallbackInfo::<Value>::get_return_value(info),
        Utils::to_local_object(address_value_from_unsigned(
            isolate,
            WasmMemoryObject::address_type(receiver.arrow().arrow().arrow()),
            ret_ as u32,
        )),
    );
}

/// WebAssembly.Memory.buffer -> ArrayBuffer
pub unsafe fn web_assembly_memory_get_buffer_impl(info: *const FunctionCallbackInfo<Value>) {
    rt::object!(js_api_scope = WasmJSApiScope::construct(info, c"WebAssembly.Memory.buffer".as_ptr()));
    let pair { first: isolate, second: thrower } = WasmJSApiScope::isolate_and_thrower(js_api_scope);
    let this_arg = DirectHandle::<Object>::from_direct_handle_js_receiver(Utils::open_direct_handle_object(Local::<
        v8_object::Object,
    >::deref(
        &FunctionCallbackInfo::<Value>::this_(info),
    )));
    if !is_wasm_memory_object(this_arg.deref_object()) {
        ErrorThrower::type_error(thrower, c"Receiver is not a %s".as_ptr(), rt::va!(*NAME_WASM_MEMORY_OBJECT.p()));
        return;
    }
    let receiver = cast::<DirectHandle<Object>, DirectHandle<WasmMemoryObject>, WasmMemoryObject, Object>(this_arg);
    let buffer = WasmMemoryObject::get_array_buffer(isolate, receiver);
    ReturnValue::<Value>::set_local::<ArrayBufferBase>(
        &mut FunctionCallbackInfo::<Value>::get_return_value(info),
        Utils::to_local_js_array_buffer(buffer),
    );
}

/// WebAssembly.Memory.toFixedLengthBuffer() -> ArrayBuffer
pub unsafe fn web_assembly_memory_to_fixed_length_buffer_impl(info: *const FunctionCallbackInfo<Value>) {
    rt::object!(js_api_scope = WasmJSApiScope::construct(info, c"WebAssembly.Memory.toFixedLengthBuffer()".as_ptr()));
    let pair { first: isolate, second: thrower } = WasmJSApiScope::isolate_and_thrower(js_api_scope);
    let this_arg = DirectHandle::<Object>::from_direct_handle_js_receiver(Utils::open_direct_handle_object(Local::<
        v8_object::Object,
    >::deref(
        &FunctionCallbackInfo::<Value>::this_(info),
    )));
    if !is_wasm_memory_object(this_arg.deref_object()) {
        ErrorThrower::type_error(thrower, c"Receiver is not a %s".as_ptr(), rt::va!(*NAME_WASM_MEMORY_OBJECT.p()));
        return;
    }
    let receiver = cast::<DirectHandle<Object>, DirectHandle<WasmMemoryObject>, WasmMemoryObject, Object>(this_arg);
    let buffer = WasmMemoryObject::change_array_buffer_resizability(
        isolate,
        receiver,
        StrongAlias::<ResizableFlagTag, bool>::from_move(false),
    );
    ReturnValue::<Value>::set_local::<ArrayBufferBase>(
        &mut FunctionCallbackInfo::<Value>::get_return_value(info),
        Utils::to_local_js_array_buffer(buffer),
    );
}

/// WebAssembly.Memory.toResizableBuffer() -> ArrayBuffer
pub unsafe fn web_assembly_memory_to_resizable_buffer_impl(info: *const FunctionCallbackInfo<Value>) {
    rt::object!(js_api_scope = WasmJSApiScope::construct(info, c"WebAssembly.Memory.toResizableBuffer()".as_ptr()));
    let pair { first: isolate, second: thrower } = WasmJSApiScope::isolate_and_thrower(js_api_scope);
    let this_arg = DirectHandle::<Object>::from_direct_handle_js_receiver(Utils::open_direct_handle_object(Local::<
        v8_object::Object,
    >::deref(
        &FunctionCallbackInfo::<Value>::this_(info),
    )));
    if !is_wasm_memory_object(this_arg.deref_object()) {
        ErrorThrower::type_error(thrower, c"Receiver is not a %s".as_ptr(), rt::va!(*NAME_WASM_MEMORY_OBJECT.p()));
        return;
    }
    let receiver = cast::<DirectHandle<Object>, DirectHandle<WasmMemoryObject>, WasmMemoryObject, Object>(this_arg);
    if !WasmMemoryObject::has_maximum_pages(receiver.arrow().arrow().arrow()) {
        ErrorThrower::type_error(thrower, c"Memory must have a maximum".as_ptr(), rt::va!());
        return;
    }
    let buffer = WasmMemoryObject::change_array_buffer_resizability(
        isolate,
        receiver,
        StrongAlias::<ResizableFlagTag, bool>::from_move(true),
    );
    ReturnValue::<Value>::set_local::<ArrayBufferBase>(
        &mut FunctionCallbackInfo::<Value>::get_return_value(info),
        Utils::to_local_js_array_buffer(buffer),
    );
}

pub unsafe fn web_assembly_exception_get_arg_impl(info: *const FunctionCallbackInfo<Value>) {
    rt::object!(js_api_scope = WasmJSApiScope::construct(info, c"WebAssembly.Exception.getArg()".as_ptr()));
    let pair { first: isolate, second: thrower } = WasmJSApiScope::isolate_and_thrower(js_api_scope);
    let this_arg = DirectHandle::<Object>::from_direct_handle_js_receiver(Utils::open_direct_handle_object(Local::<
        v8_object::Object,
    >::deref(
        &FunctionCallbackInfo::<Value>::this_(info),
    )));
    if !is_wasm_exception_package(this_arg.deref_object()) {
        ErrorThrower::type_error(thrower, c"Receiver is not a %s".as_ptr(), rt::va!(*NAME_WASM_EXCEPTION_PACKAGE.p()));
        return;
    }
    let exception =
        cast::<DirectHandle<Object>, DirectHandle<WasmExceptionPackage>, WasmExceptionPackage, Object>(this_arg);
    let mut tag_object = DirectHandle::<WasmTagObject>::new();
    if !get_first_argument_as_tag(info, thrower).to_handle(&raw mut tag_object) {
        return;
    }
    let mut maybe_index = enforce_uint32(
        c"Index".as_ptr(),
        Utils::open_direct_handle_data(
            Local::<Value>::deref(&FunctionCallbackInfo::<Value>::index(info, 1)) as *const Data
        ),
        isolate,
        thrower,
    );
    if !maybe_index.to_bool() {
        return;
    }
    let index = *optional::<u32>::deref_mut(&raw mut maybe_index);
    let maybe_values = WasmExceptionPackage::get_exception_values(isolate, exception);
    let this_tag = WasmExceptionPackage::get_exception_tag(isolate, exception);
    if WasmTagObject::tag(tag_object.arrow().arrow().arrow()).base.ne(this_tag.deref_object().base) {
        ErrorThrower::type_error(thrower, c"First argument does not match the exception tag".as_ptr(), rt::va!());
        return;
    }
    let sig = TypeCanonicalizer::lookup_function_signature(
        get_type_canonicalizer(),
        CanonicalTypeIndex {
            base: TypeIndex { index: WasmTagObject::canonical_type_index(tag_object.arrow().arrow().arrow()) as u32 },
        },
    );
    let values = cast::<DirectHandle<Object>, DirectHandle<fixed_array::FixedArray>, fixed_array::FixedArray, Object>(
        maybe_values,
    );
    if index >= Signature::<CanonicalValueType>::parameter_count(sig as *const Signature<CanonicalValueType>) as u32 {
        ErrorThrower::range_error(thrower, c"Index out of range".as_ptr(), rt::va!());
        return;
    }
    // First, find the index in the values array.
    let mut decode_index: u32 = 0;
    // Since the bounds check above passed, the cast to int is safe.
    for i in 0..index as i32 {
        match Signature::<CanonicalValueType>::get_param(sig as *const Signature<CanonicalValueType>, i as usize)
            .base
            .kind()
        {
            ValueKind::I32 | ValueKind::F32 => {
                decode_index = decode_index.wrapping_add(2);
            }
            ValueKind::I64 | ValueKind::F64 => {
                decode_index = decode_index.wrapping_add(4);
            }
            ValueKind::Ref | ValueKind::RefNull => {
                decode_index = decode_index.wrapping_add(1);
            }
            ValueKind::S128 => {
                decode_index = decode_index.wrapping_add(8);
            }
            ValueKind::I8 | ValueKind::I16 | ValueKind::F16 | ValueKind::Void | ValueKind::Top | ValueKind::Bottom => {
                unreachable!();
            }
        }
    }
    // Decode the value at {decode_index}.
    let mut return_value = FunctionCallbackInfo::<Value>::get_return_value(info);
    match Signature::<CanonicalValueType>::get_param(sig as *const Signature<CanonicalValueType>, index as usize)
        .base
        .kind()
    {
        ValueKind::I32 => {
            let mut u32_bits: u32 = 0;
            decode_i32_exception_value(values, &raw mut decode_index, &raw mut u32_bits);
            ReturnValue::<Value>::set_i32(&raw mut return_value, u32_bits as i32);
        }
        ValueKind::I64 => {
            let mut u64_bits: usize = 0;
            decode_i64_exception_value(values, &raw mut decode_index, &raw mut u64_bits);
            ReturnValue::<Value>::set_local::<v8_primitive::BigInt>(
                &raw mut return_value,
                Utils::to_local::<BigInt, v8_primitive::BigInt>(BigInt::from_int64::<Isolate, Factory>(
                    isolate,
                    u64_bits as isize,
                    AllocationType::Young,
                )),
            );
        }
        ValueKind::F32 => {
            let mut f32_bits: u32 = 0;
            decode_i32_exception_value(values, &raw mut decode_index, &raw mut f32_bits);
            ReturnValue::<Value>::set_f64(&raw mut return_value, bit_cast::<u32, f32>(&raw const f32_bits) as f64);
        }
        ValueKind::F64 => {
            let mut f64_bits: usize = 0;
            decode_i64_exception_value(values, &raw mut decode_index, &raw mut f64_bits);
            ReturnValue::<Value>::set_f64(&raw mut return_value, bit_cast::<usize, f64>(&raw const f64_bits));
        }
        ValueKind::Ref | ValueKind::RefNull => {
            let obj = DirectHandle::<Object>::with_object_object(
                <TaggedArrayBase<fixed_array::FixedArray, Object>>::get(
                    values.arrow().arrow().arrow() as *const TaggedArrayBase<fixed_array::FixedArray, Object>,
                    decode_index,
                ),
                isolate,
            );
            if !wasm_object_to_js_return_value(
                &raw mut return_value,
                obj,
                Signature::<CanonicalValueType>::get_param(sig as *const Signature<CanonicalValueType>, index as usize)
                    .base,
                isolate,
                thrower,
            ) {
                return;
            }
        }
        ValueKind::S128 => {
            ErrorThrower::type_error(thrower, c"Invalid type v128".as_ptr(), rt::va!());
        }
        ValueKind::I8 | ValueKind::I16 | ValueKind::F16 | ValueKind::Void | ValueKind::Top | ValueKind::Bottom => {
            unreachable!();
        }
    }
}

pub unsafe fn web_assembly_exception_is_impl(info: *const FunctionCallbackInfo<Value>) {
    rt::object!(js_api_scope = WasmJSApiScope::construct(info, c"WebAssembly.Exception.is()".as_ptr()));
    let pair { first: isolate, second: thrower } = WasmJSApiScope::isolate_and_thrower(js_api_scope);
    let this_arg = DirectHandle::<Object>::from_direct_handle_js_receiver(Utils::open_direct_handle_object(Local::<
        v8_object::Object,
    >::deref(
        &FunctionCallbackInfo::<Value>::this_(info),
    )));
    if !is_wasm_exception_package(this_arg.deref_object()) {
        ErrorThrower::type_error(thrower, c"Receiver is not a %s".as_ptr(), rt::va!(*NAME_WASM_EXCEPTION_PACKAGE.p()));
        return;
    }
    let exception =
        cast::<DirectHandle<Object>, DirectHandle<WasmExceptionPackage>, WasmExceptionPackage, Object>(this_arg);
    let tag = WasmExceptionPackage::get_exception_tag(isolate, exception);
    let mut tag_object = DirectHandle::<WasmTagObject>::new();
    if !get_first_argument_as_tag(info, thrower).to_handle(&raw mut tag_object) {
        return;
    }
    ReturnValue::<Value>::set_bool(
        &mut FunctionCallbackInfo::<Value>::get_return_value(info),
        WasmTagObject::tag(tag_object.arrow().arrow().arrow()).base.eq(tag.deref_object().base),
    );
}

pub unsafe fn web_assembly_exception_get_stack_impl(info: *const FunctionCallbackInfo<Value>) {
    rt::object!(js_api_scope = WasmJSApiScope::construct(info, c"WebAssembly.Exception.stack()".as_ptr()));
    let thrower = WasmJSApiScope::thrower(js_api_scope);
    let this_arg = DirectHandle::<Object>::from_direct_handle_js_receiver(Utils::open_direct_handle_object(Local::<
        v8_object::Object,
    >::deref(
        &FunctionCallbackInfo::<Value>::this_(info),
    )));
    if !is_wasm_exception_package(this_arg.deref_object()) {
        ErrorThrower::type_error(thrower, c"Receiver is not a %s".as_ptr(), rt::va!(*NAME_WASM_EXCEPTION_PACKAGE.p()));
        return;
    }
    let exception =
        cast::<DirectHandle<Object>, DirectHandle<WasmExceptionPackage>, WasmExceptionPackage, Object>(this_arg);
    ReturnValue::<Value>::set_undefined(&mut FunctionCallbackInfo::<Value>::get_return_value(info));
}

pub unsafe fn web_assembly_global_get_value_common(js_api_scope: *mut WasmJSApiScope) {
    let pair { first: isolate, second: thrower } = WasmJSApiScope::isolate_and_thrower(js_api_scope);
    let info = WasmJSApiScope::callback_info(js_api_scope); // Needed by EXTRACT_THIS.
    let this_arg = DirectHandle::<Object>::from_direct_handle_js_receiver(Utils::open_direct_handle_object(Local::<
        v8_object::Object,
    >::deref(
        &FunctionCallbackInfo::<Value>::this_(info),
    )));
    if !is_wasm_global_object(this_arg.deref_object()) {
        ErrorThrower::type_error(thrower, c"Receiver is not a %s".as_ptr(), rt::va!(*NAME_WASM_GLOBAL_OBJECT.p()));
        return;
    }
    let receiver = cast::<DirectHandle<Object>, DirectHandle<WasmGlobalObject>, WasmGlobalObject, Object>(this_arg);
    let mut return_value = FunctionCallbackInfo::<Value>::get_return_value(info);
    let receiver_type = WasmGlobalObject::unsafe_type(receiver.arrow().arrow().arrow());
    match receiver_type.base.kind() {
        ValueKind::I32 => {
            ReturnValue::<Value>::set_i32(
                &raw mut return_value,
                WasmGlobalObject::get_i32(receiver.arrow().arrow().arrow()),
            );
        }
        ValueKind::I64 => {
            ReturnValue::<Value>::set_local::<v8_primitive::BigInt>(
                &raw mut return_value,
                Utils::to_local::<BigInt, v8_primitive::BigInt>(BigInt::from_int64::<Isolate, Factory>(
                    isolate,
                    WasmGlobalObject::get_i64(receiver.arrow().arrow().arrow()),
                    AllocationType::Young,
                )),
            );
        }
        ValueKind::F32 => {
            ReturnValue::<Value>::set_f64(
                &raw mut return_value,
                WasmGlobalObject::get_f32(receiver.arrow().arrow().arrow()) as f64,
            );
        }
        ValueKind::F64 => {
            ReturnValue::<Value>::set_f64(
                &raw mut return_value,
                WasmGlobalObject::get_f64(receiver.arrow().arrow().arrow()),
            );
        }
        ValueKind::S128 => {
            ErrorThrower::type_error(thrower, c"Can't get the value of s128 WebAssembly.Global".as_ptr(), rt::va!());
        }
        ValueKind::Ref | ValueKind::RefNull => {
            if !wasm_object_to_js_return_value(
                &raw mut return_value,
                WasmGlobalObject::get_ref(receiver.arrow().arrow().arrow()),
                receiver_type.base,
                isolate,
                thrower,
            ) {}
        }
        ValueKind::I8 | ValueKind::I16 | ValueKind::F16 | ValueKind::Top | ValueKind::Bottom | ValueKind::Void => {
            unreachable!();
        }
    }
}

/// WebAssembly.Global.valueOf() -> num
pub unsafe fn web_assembly_global_value_of_impl(info: *const FunctionCallbackInfo<Value>) {
    rt::object!(js_api_scope = WasmJSApiScope::construct(info, c"WebAssembly.Global.valueOf()".as_ptr()));
    web_assembly_global_get_value_common(js_api_scope);
}

/// get WebAssembly.Global.value -> num
pub unsafe fn web_assembly_global_get_value_impl(info: *const FunctionCallbackInfo<Value>) {
    rt::object!(js_api_scope = WasmJSApiScope::construct(info, c"get WebAssembly.Global.value)".as_ptr()));
    web_assembly_global_get_value_common(js_api_scope);
}

/// set WebAssembly.Global.value(num)
pub unsafe fn web_assembly_global_set_value_impl(info: *const FunctionCallbackInfo<Value>) {
    rt::object!(js_api_scope = WasmJSApiScope::construct(info, c"set WebAssembly.Global.value)".as_ptr()));
    let pair { first: isolate, second: thrower } = WasmJSApiScope::isolate_and_thrower(js_api_scope);
    let this_arg = DirectHandle::<Object>::from_direct_handle_js_receiver(Utils::open_direct_handle_object(Local::<
        v8_object::Object,
    >::deref(
        &FunctionCallbackInfo::<Value>::this_(info),
    )));
    if !is_wasm_global_object(this_arg.deref_object()) {
        ErrorThrower::type_error(thrower, c"Receiver is not a %s".as_ptr(), rt::va!(*NAME_WASM_GLOBAL_OBJECT.p()));
        return;
    }
    let receiver = cast::<DirectHandle<Object>, DirectHandle<WasmGlobalObject>, WasmGlobalObject, Object>(this_arg);
    if WasmGlobalObject::is_mutable(receiver.arrow().arrow().arrow()) == 0 {
        ErrorThrower::type_error(thrower, c"Can't set the value of an immutable global.".as_ptr(), rt::va!());
        return;
    }
    let mut value = Utils::open_direct_handle_data(
        Local::<Value>::deref(&FunctionCallbackInfo::<Value>::index(info, 0)) as *const Data,
    );
    let unsafe_type = WasmGlobalObject::unsafe_type(receiver.arrow().arrow().arrow());
    match unsafe_type.base.kind() {
        ValueKind::I32 => {
            let mut int32_value = DirectHandle::<Object>::new();
            if !Object::to_int32_direct_handle(isolate, value).to_handle_2::<Object>(&raw mut int32_value) {
                return;
            }
            WasmGlobalObject::set_i32(receiver.arrow().arrow().arrow(), number_to_int32(int32_value.deref_object()));
        }
        ValueKind::I64 => {
            let mut bigint_value = DirectHandle::<BigInt>::new();
            if !BigInt::from_object_direct_handle(isolate, value).to_handle(&raw mut bigint_value) {
                return;
            }
            WasmGlobalObject::set_i64(
                receiver.arrow().arrow().arrow(),
                BigInt::as_int64(bigint_value.arrow().arrow().arrow(), std::ptr::null_mut::<bool>()),
            );
        }
        ValueKind::F32 => {
            let mut number_value = DirectHandleHeapNumber::new();
            if !Object::to_number_object_direct_handle(isolate, value).to_handle(&raw mut number_value) {
                return;
            }
            WasmGlobalObject::set_f32(
                receiver.arrow().arrow().arrow(),
                double_to_float32(Object::number_value(number_value.deref_3())),
            );
        }
        ValueKind::F64 => {
            let mut number_value = DirectHandleHeapNumber::new();
            if !Object::to_number_object_direct_handle(isolate, value).to_handle(&raw mut number_value) {
                return;
            }
            WasmGlobalObject::set_f64(receiver.arrow().arrow().arrow(), Object::number_value(number_value.deref_3()));
        }
        ValueKind::S128 => {
            ErrorThrower::type_error(thrower, c"Can't set the value of s128 WebAssembly.Global".as_ptr(), rt::va!());
        }
        ValueKind::Ref | ValueKind::RefNull => {
            let module: *const WasmModule = if WasmGlobalObject::has_trusted_data(receiver.arrow().arrow().arrow()) {
                WasmTrustedInstanceData::module(
                    WasmGlobalObject::trusted_data(
                        receiver.arrow().arrow().arrow(),
                        IsolateForSandbox::new::<Isolate>(isolate),
                    )
                    .arrow(),
                )
            } else {
                std::ptr::null::<WasmModule>()
            };
            let mut error_message = std::ptr::null::<i8>();
            if !js_to_wasm_object_wasm_module(isolate, module, value, unsafe_type, &raw mut error_message)
                .to_handle(&raw mut value)
            {
                ErrorThrower::type_error(thrower, c"%s".as_ptr(), rt::va!(error_message));
                return;
            }
            WasmGlobalObject::set_ref(receiver.arrow().arrow().arrow(), value);
        }
        ValueKind::I8 | ValueKind::I16 | ValueKind::F16 | ValueKind::Top | ValueKind::Bottom | ValueKind::Void => {
            unreachable!();
        }
    }
}

pub unsafe fn web_assembly_compile(info: *const FunctionCallbackInfo<Value>) { web_assembly_compile_impl(info); }

pub unsafe fn web_assembly_exception_get_arg(info: *const FunctionCallbackInfo<Value>) {
    web_assembly_exception_get_arg_impl(info);
}

pub unsafe fn web_assembly_exception_get_stack(info: *const FunctionCallbackInfo<Value>) {
    web_assembly_exception_get_stack_impl(info);
}

pub unsafe fn web_assembly_exception_is(info: *const FunctionCallbackInfo<Value>) {
    web_assembly_exception_is_impl(info);
}

pub unsafe fn web_assembly_global_get_value(info: *const FunctionCallbackInfo<Value>) {
    web_assembly_global_get_value_impl(info);
}

pub unsafe fn web_assembly_global_set_value(info: *const FunctionCallbackInfo<Value>) {
    web_assembly_global_set_value_impl(info);
}

pub unsafe fn web_assembly_global_value_of(info: *const FunctionCallbackInfo<Value>) {
    web_assembly_global_value_of_impl(info);
}

pub unsafe fn web_assembly_instance_get_exports(info: *const FunctionCallbackInfo<Value>) {
    web_assembly_instance_get_exports_impl(info);
}

pub unsafe fn web_assembly_instantiate(info: *const FunctionCallbackInfo<Value>) {
    web_assembly_instantiate_impl(info);
}

pub unsafe fn web_assembly_memory_get_buffer(info: *const FunctionCallbackInfo<Value>) {
    web_assembly_memory_get_buffer_impl(info);
}

pub unsafe fn web_assembly_memory_grow(info: *const FunctionCallbackInfo<Value>) {
    web_assembly_memory_grow_impl(info);
}

pub unsafe fn web_assembly_memory_map_descriptor(info: *const FunctionCallbackInfo<Value>) {
    web_assembly_memory_map_descriptor_impl(info);
}

pub unsafe fn web_assembly_memory_map_descriptor_map(info: *const FunctionCallbackInfo<Value>) {
    web_assembly_memory_map_descriptor_map_impl(info);
}

pub unsafe fn web_assembly_memory_map_descriptor_unmap(info: *const FunctionCallbackInfo<Value>) {
    web_assembly_memory_map_descriptor_unmap_impl(info);
}

pub unsafe fn web_assembly_memory_to_fixed_length_buffer(info: *const FunctionCallbackInfo<Value>) {
    web_assembly_memory_to_fixed_length_buffer_impl(info);
}

pub unsafe fn web_assembly_memory_to_resizable_buffer(info: *const FunctionCallbackInfo<Value>) {
    web_assembly_memory_to_resizable_buffer_impl(info);
}

pub unsafe fn web_assembly_module_custom_sections(info: *const FunctionCallbackInfo<Value>) {
    web_assembly_module_custom_sections_impl(info);
}

pub unsafe fn web_assembly_module_exports(info: *const FunctionCallbackInfo<Value>) {
    web_assembly_module_exports_impl(info);
}

pub unsafe fn web_assembly_module_imports(info: *const FunctionCallbackInfo<Value>) {
    web_assembly_module_imports_impl(info);
}

pub unsafe fn web_assembly_table_get(info: *const FunctionCallbackInfo<Value>) { web_assembly_table_get_impl(info); }

pub unsafe fn web_assembly_table_get_length(info: *const FunctionCallbackInfo<Value>) {
    web_assembly_table_get_length_impl(info);
}

pub unsafe fn web_assembly_table_grow(info: *const FunctionCallbackInfo<Value>) { web_assembly_table_grow_impl(info); }

pub unsafe fn web_assembly_table_set(info: *const FunctionCallbackInfo<Value>) { web_assembly_table_set_impl(info); }

pub unsafe fn web_assembly_validate(info: *const FunctionCallbackInfo<Value>) { web_assembly_validate_impl(info); }

/// TODO(titzer): we use the API to create the function template because the
/// internal guts are too ugly to replicate here.
pub unsafe fn new_function_template(
    isolate: *mut Isolate,
    func: Option<unsafe fn(*const FunctionCallbackInfo<Value>)>,
    side_effect_type: SideEffectType,
) -> DirectHandle<FunctionTemplateInfo> {
    let v8_isolate = isolate as *mut v8_isolate::Isolate;
    let templ = FunctionTemplate::make(
        v8_isolate,
        func,
        Local::<Data>::new(),
        Local::<v8_template::Signature>::new(),
        0,
        ConstructorBehavior::Throw,
        side_effect_type,
        std::ptr::null::<CFunction>(),
        0,
        0,
        0,
    );
    Utils::open_direct_handle_function_template(Local::<FunctionTemplate>::deref(&raw const templ))
}

pub unsafe fn create_func(
    isolate: *mut Isolate,
    name: DirectHandle<String>,
    func: Option<unsafe fn(*const FunctionCallbackInfo<Value>)>,
    side_effect_type: SideEffectType,
) -> DirectHandle<JSFunction> {
    let temp = new_function_template(isolate, func, side_effect_type);
    let function = DirectHandle::<JSFunction>::from_handle(
        ApiNatives::instantiate_function(isolate, temp, MaybeDirectHandle::<Name>::from_direct_handle_string(name))
            .to_handle_checked(),
    );
    function
}

pub unsafe fn install_func(
    isolate: *mut Isolate,
    object: DirectHandle<JSObject>,
    str_: *const i8,
    func: Option<unsafe fn(*const FunctionCallbackInfo<Value>)>,
    length: i32,
    side_effect_type: SideEffectType,
) {
    let name = v8_str(isolate, str_);
    let function = create_func(isolate, name, func, side_effect_type);
    SharedFunctionInfo::set_length(JSFunction::shared(function.arrow().arrow().arrow()).arrow(), length as u16);
    check!(
        !JSObject::has_real_named_property(isolate, object, DirectHandle::<Name>::from_direct_handle(name))
            .from_maybe(&true),
        c"!JSObject::HasRealNamedProperty(isolate, object, name).FromMaybe(true)"
    );
    check!(
        Map::is_extensible(HeapObject::map(object.arrow().arrow().arrow() as *const HeapObject).arrow()),
        c"object->map()->is_extensible()"
    );
    JSObject::add_property(
        isolate,
        object,
        DirectHandle::<Name>::from_direct_handle(name),
        DirectHandle::<Object>::from_direct_handle_js_function(function),
        NONE,
    );
}

pub unsafe fn create_constructor_func(
    isolate: *mut Isolate,
    name: DirectHandle<String>,
    builtin: Builtin,
    length: i32,
) -> DirectHandle<JSFunction> {
    let sfi = DirectHandle::<SharedFunctionInfo>::from_handle(Factory::new_shared_function_info_for_builtin(
        Isolate::factory(isolate),
        MaybeDirectHandle::<String>::from_direct_handle(name),
        builtin,
        length,
        DONT_ADAPT,
        FunctionKind::NormalFunction,
    ));
    SharedFunctionInfo::set_language_mode(sfi.arrow().arrow().arrow(), LanguageMode::Strict);
    SharedFunctionInfo::set_native(sfi.arrow().arrow().arrow(), true);
    // WebIDL interface constructors have a read-only `prototype` property;
    // JSFunction::get_derived_map also relies on this when falling back to the
    // intrinsic default prototype.
    let function: DirectHandle<JSFunction> = {
        rt::local!(
            t = JSFunctionBuilder::construct(
                isolate,
                sfi,
                DirectHandle::<contexts::Context>::from_handle_native_context(Isolate::native_context(isolate))
            )
        );
        DirectHandle::<JSFunction>::from_handle(JSFunctionBuilder::build(JSFunctionBuilder::set_map(
            t,
            DirectHandle::<Map>::from_handle(Isolate::function_with_readonly_prototype_map(isolate)),
        )))
    };
    function
}

pub unsafe fn install_constructor_func(
    isolate: *mut Isolate,
    object: DirectHandle<JSObject>,
    str_: *const i8,
    builtin: Builtin,
    length: i32,
) -> DirectHandle<JSFunction> {
    let name = v8_str(isolate, str_);
    let function = create_constructor_func(isolate, name, builtin, length);
    check!(
        !JSObject::has_real_named_property(isolate, object, DirectHandle::<Name>::from_direct_handle(name))
            .from_maybe(&true),
        c"!JSObject::HasRealNamedProperty(isolate, object, name).FromMaybe(true)"
    );
    check!(
        Map::is_extensible(HeapObject::map(object.arrow().arrow().arrow() as *const HeapObject).arrow()),
        c"object->map()->is_extensible()"
    );
    JSObject::add_property(
        isolate,
        object,
        DirectHandle::<Name>::from_direct_handle(name),
        DirectHandle::<Object>::from_direct_handle_js_function(function),
        DONT_ENUM,
    );
    function
}

pub unsafe fn getter_name(isolate: *mut Isolate, name: DirectHandle<String>) -> DirectHandle<String> {
    Name::to_function_name_with_prefix(
        isolate,
        DirectHandle::<Name>::from_direct_handle(name),
        DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::get_string(Isolate::factory(
            isolate,
        )
            as *mut FactoryBase<Factory>)),
    )
    .to_handle_checked()
}

pub unsafe fn install_getter(
    isolate: *mut Isolate,
    object: DirectHandle<JSObject>,
    str_: *const i8,
    func: Option<unsafe fn(*const FunctionCallbackInfo<Value>)>,
) {
    let name = v8_str(isolate, str_);
    let function = create_func(isolate, getter_name(isolate, name), func, SideEffectType::HasNoSideEffect);
    JSObject::define_own_accessor_ignore_attributes_js_object(
        object,
        DirectHandle::<Name>::from_direct_handle(name),
        DirectHandle::<Object>::from_direct_handle_js_function(function),
        DirectHandle::<Object>::from_handle_null(FactoryBase::<Factory>::null_value(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>
        )),
        NONE,
    )
    .check();
}

pub unsafe fn setter_name(isolate: *mut Isolate, name: DirectHandle<String>) -> DirectHandle<String> {
    Name::to_function_name_with_prefix(
        isolate,
        DirectHandle::<Name>::from_direct_handle(name),
        DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::set_string_2(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
    )
    .to_handle_checked()
}

pub unsafe fn install_getter_setter(
    isolate: *mut Isolate,
    object: DirectHandle<JSObject>,
    str_: *const i8,
    getter: Option<unsafe fn(*const FunctionCallbackInfo<Value>)>,
    setter: Option<unsafe fn(*const FunctionCallbackInfo<Value>)>,
) {
    let name = v8_str(isolate, str_);
    let getter_func = create_func(isolate, getter_name(isolate, name), getter, SideEffectType::HasNoSideEffect);
    let setter_func = create_func(isolate, setter_name(isolate, name), setter, SideEffectType::HasSideEffect);
    SharedFunctionInfo::set_length(JSFunction::shared(setter_func.arrow().arrow().arrow()).arrow(), 1);
    JSObject::define_own_accessor_ignore_attributes_js_object(
        object,
        DirectHandle::<Name>::from_direct_handle(name),
        DirectHandle::<Object>::from_direct_handle_js_function(getter_func),
        DirectHandle::<Object>::from_direct_handle_js_function(setter_func),
        NONE,
    )
    .check();
}

pub unsafe fn setup_constructor(
    isolate: *mut Isolate,
    constructor: DirectHandle<JSFunction>,
    context_index: ContextField,
    instance_type: InstanceType,
    instance_size: i32,
    name: *const i8,
    in_object_properties: i32,
) -> DirectHandle<JSObject> {
    // Needed by fast_initialize_derived_map so subclass maps preserve in-object
    // fields (e.g. for WebAssembly.Exception).
    SharedFunctionInfo::set_expected_nof_properties(
        JSFunction::shared(constructor.arrow().arrow().arrow()).arrow(),
        in_object_properties as u8,
    );
    JSFunction::ensure_has_initial_map(isolate, constructor);
    let proto = DirectHandle::<JSObject>::with_object(
        cast::<Tagged<JSReceiver>, Tagged<JSObject>, JSObject, JSReceiver>(JSFunction::instance_prototype(
            constructor.arrow().arrow().arrow(),
        )),
        isolate,
    );
    let map = Factory::new_contextful_map(
        Isolate::factory(isolate),
        DirectHandle::<JSReceiver>::from_direct_handle_js_function(constructor),
        instance_type,
        instance_size,
        ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
        in_object_properties,
        AllocationType::Map,
    );
    JSFunction::set_initial_map(
        isolate,
        constructor,
        map,
        DirectHandleNullJSPrototype::from_direct_handle_js_object(proto),
    );
    let ro_attributes = DONT_ENUM | READ_ONLY;
    JSObject::add_property(
        isolate,
        proto,
        DirectHandle::<Name>::from_handle_symbol(FactoryBase::<Factory>::to_string_tag_symbol(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        DirectHandle::<Object>::from_direct_handle(v8_str(isolate, name)),
        ro_attributes,
    );
    // Record the native context index on the constructor so
    // JSFunction::get_derived_map can look up the realm's intrinsic default
    // prototype when `new.target.prototype` is not a JSReceiver.
    JSObject::add_property(
        isolate,
        DirectHandle::<JSObject>::from_direct_handle_js_function(constructor),
        DirectHandle::<Name>::from_handle_symbol(FactoryBase::<Factory>::native_context_index_symbol::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        DirectHandle::<Object>::from_direct_handle_smi(direct_handle_tagged::<TaggedSmi, Smi>(
            Smi::from_int(context_index as i32),
            isolate,
        )),
        ro_attributes,
    );
    contexts::Context::set_no_cell(
        Isolate::native_context(isolate).arrow().arrow() as *mut contexts::Context,
        context_index as i32,
        TaggedObject::from_tagged_impl(constructor.deref().base.base),
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    proto
}

pub static WASM_EXCEPTION_TAG_PARAMS: rt::Const<[ValueType; 1]> =
    rt::Const::new([ValueType { base: ValueTypeBase { bit_field: 6149 } }]);

pub static WASM_EXCEPTION_TAG_SIGNATURE: rt::Const<Signature<ValueType>> = rt::Const::new(Signature::<ValueType> {
    return_count: 0,
    parameter_count: 1,
    reps: WASM_EXCEPTION_TAG_PARAMS.p() as *const ValueType,
});

impl WasmJs {
    pub unsafe fn prepare_for_snapshot(isolate: *mut Isolate) {
        let global = DirectHandle::<JSGlobalObject>::from_handle(Isolate::global_object(isolate));
        let native_context = DirectHandle::<NativeContext>::with_object(
            JSGlobalObject::native_context(global.arrow().arrow().arrow()),
            isolate,
        );
        check!(
            is_undefined_object(contexts::Context::get_no_cell(
                native_context.arrow().arrow().arrow() as *mut contexts::Context,
                ContextField::WASM_WEBASSEMBLY_OBJECT_INDEX as i32
            )),
            c"IsUndefined( native_context->GetNoCell(Context::WASM_WEBASSEMBLY_OBJECT_INDEX))"
        );
        check!(
            is_undefined_object(contexts::Context::get_no_cell(
                native_context.arrow().arrow().arrow() as *mut contexts::Context,
                ContextField::WASM_MODULE_CONSTRUCTOR_INDEX as i32
            )),
            c"IsUndefined( native_context->GetNoCell(Context::WASM_MODULE_CONSTRUCTOR_INDEX))"
        );
        let f = Isolate::factory(isolate);
        // Create the WebAssembly object.
        let web_assembly_string = v8_str(isolate, c"WebAssembly".as_ptr());
        // Not supposed to be called, hence using the Illegal builtin as code.
        let sfi = DirectHandle::<SharedFunctionInfo>::from_handle(Factory::new_shared_function_info_for_builtin(
            f,
            MaybeDirectHandle::<String>::from_direct_handle(web_assembly_string),
            builtin::Illegal,
            0,
            DONT_ADAPT,
            FunctionKind::NormalFunction,
        ));
        SharedFunctionInfo::set_language_mode(sfi.arrow().arrow().arrow(), LanguageMode::Strict);
        let ctor: DirectHandle<JSFunction> = {
            rt::local!(
                t = JSFunctionBuilder::construct(
                    isolate,
                    sfi,
                    DirectHandle::<contexts::Context>::from_direct_handle_native_context(native_context)
                )
            );
            DirectHandle::<JSFunction>::from_handle(JSFunctionBuilder::build(t))
        };
        JSFunction::set_prototype(
            isolate,
            ctor,
            DirectHandle::<Object>::from_handle_js_object(Isolate::initial_object_prototype(isolate)),
        );
        let webassembly = DirectHandle::<JSObject>::from_handle(Factory::new_js_object(
            f,
            ctor,
            AllocationType::Old,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        contexts::Context::set_wasm_webassembly_object(
            native_context.arrow().arrow().arrow() as *mut contexts::Context,
            webassembly.deref(),
        );
        JSObject::add_property(
            isolate,
            webassembly,
            DirectHandle::<Name>::from_handle_symbol(FactoryBase::<Factory>::to_string_tag_symbol(
                f as *mut FactoryBase<Factory>,
            )),
            DirectHandle::<Object>::from_direct_handle(web_assembly_string),
            RO_ATTRIBUTES,
        );
        install_func(
            isolate,
            webassembly,
            c"compile".as_ptr(),
            Some(web_assembly_compile),
            1,
            SideEffectType::HasSideEffect,
        );
        install_func(
            isolate,
            webassembly,
            c"validate".as_ptr(),
            Some(web_assembly_validate),
            1,
            SideEffectType::HasSideEffect,
        );
        install_func(
            isolate,
            webassembly,
            c"instantiate".as_ptr(),
            Some(web_assembly_instantiate),
            1,
            SideEffectType::HasSideEffect,
        );
        // Create the Module object.
        Self::install_module(isolate, webassembly);
        // Create the Instance object.
        let instance_constructor =
            install_constructor_func(isolate, webassembly, c"Instance".as_ptr(), builtin::WebAssemblyInstance, 1);
        let instance_proto = setup_constructor(
            isolate,
            instance_constructor,
            ContextField::WASM_INSTANCE_CONSTRUCTOR_INDEX,
            instance_types::WASM_INSTANCE_OBJECT_TYPE,
            WasmInstanceObject::HEADER_SIZE,
            c"WebAssembly.Instance".as_ptr(),
            0,
        );
        install_getter(isolate, instance_proto, c"exports".as_ptr(), Some(web_assembly_instance_get_exports));
        // Create the Table object.
        let table_constructor =
            install_constructor_func(isolate, webassembly, c"Table".as_ptr(), builtin::WebAssemblyTable, 1);
        let table_proto = setup_constructor(
            isolate,
            table_constructor,
            ContextField::WASM_TABLE_CONSTRUCTOR_INDEX,
            instance_types::WASM_TABLE_OBJECT_TYPE,
            WasmTableObject::HEADER_SIZE,
            c"WebAssembly.Table".as_ptr(),
            0,
        );
        install_getter(isolate, table_proto, c"length".as_ptr(), Some(web_assembly_table_get_length));
        install_func(
            isolate,
            table_proto,
            c"grow".as_ptr(),
            Some(web_assembly_table_grow),
            1,
            SideEffectType::HasSideEffect,
        );
        install_func(
            isolate,
            table_proto,
            c"set".as_ptr(),
            Some(web_assembly_table_set),
            1,
            SideEffectType::HasSideEffect,
        );
        install_func(
            isolate,
            table_proto,
            c"get".as_ptr(),
            Some(web_assembly_table_get),
            1,
            SideEffectType::HasNoSideEffect,
        );
        // Create the Memory object.
        let memory_constructor =
            install_constructor_func(isolate, webassembly, c"Memory".as_ptr(), builtin::WebAssemblyMemory, 1);
        let memory_proto = setup_constructor(
            isolate,
            memory_constructor,
            ContextField::WASM_MEMORY_CONSTRUCTOR_INDEX,
            instance_types::WASM_MEMORY_OBJECT_TYPE,
            WasmMemoryObject::HEADER_SIZE,
            c"WebAssembly.Memory".as_ptr(),
            0,
        );
        install_func(
            isolate,
            memory_proto,
            c"grow".as_ptr(),
            Some(web_assembly_memory_grow),
            1,
            SideEffectType::HasSideEffect,
        );
        install_getter(isolate, memory_proto, c"buffer".as_ptr(), Some(web_assembly_memory_get_buffer));
        install_func(
            isolate,
            memory_proto,
            c"toFixedLengthBuffer".as_ptr(),
            Some(web_assembly_memory_to_fixed_length_buffer),
            0,
            SideEffectType::HasSideEffect,
        );
        install_func(
            isolate,
            memory_proto,
            c"toResizableBuffer".as_ptr(),
            Some(web_assembly_memory_to_resizable_buffer),
            0,
            SideEffectType::HasSideEffect,
        );
        // Create the Global object.
        let global_constructor =
            install_constructor_func(isolate, webassembly, c"Global".as_ptr(), builtin::WebAssemblyGlobal, 1);
        let global_proto = setup_constructor(
            isolate,
            global_constructor,
            ContextField::WASM_GLOBAL_CONSTRUCTOR_INDEX,
            instance_types::WASM_GLOBAL_OBJECT_TYPE,
            WasmGlobalObject::HEADER_SIZE,
            c"WebAssembly.Global".as_ptr(),
            0,
        );
        install_func(
            isolate,
            global_proto,
            c"valueOf".as_ptr(),
            Some(web_assembly_global_value_of),
            0,
            SideEffectType::HasNoSideEffect,
        );
        install_getter_setter(
            isolate,
            global_proto,
            c"value".as_ptr(),
            Some(web_assembly_global_get_value),
            Some(web_assembly_global_set_value),
        );
        // Create the Exception object.
        let tag_constructor =
            install_constructor_func(isolate, webassembly, c"Tag".as_ptr(), builtin::WebAssemblyTag, 1);
        setup_constructor(
            isolate,
            tag_constructor,
            ContextField::WASM_TAG_CONSTRUCTOR_INDEX,
            instance_types::WASM_TAG_OBJECT_TYPE,
            WasmTagObject::HEADER_SIZE,
            c"WebAssembly.Tag".as_ptr(),
            0,
        );
        let js_tag = WasmExceptionTag::make(isolate, 0);
        // Note the canonical_type_index is reset in WasmJs::install s.t.
        // type_canonicalizer bookkeeping remains valid.
        let js_tag_object = DirectHandle::<JSObject>::from_direct_handle_wasm_tag_object(WasmTagObject::make(
            isolate,
            WASM_EXCEPTION_TAG_SIGNATURE.p(),
            INITIAL_CANONICAL_TYPE_INDEX,
            DirectHandle::<HeapObject>::from_direct_handle_wasm_exception_tag(js_tag),
            DirectHandle::<WasmTrustedInstanceData>::new(),
            MaybeDirectHandle::<Map>::new(),
        ));
        contexts::Context::set_wasm_js_tag(
            native_context.arrow().arrow().arrow() as *mut contexts::Context,
            js_tag_object.deref(),
        );
        JSObject::add_property_str(
            isolate,
            webassembly,
            c"JSTag".as_ptr(),
            DirectHandle::<Object>::from_direct_handle_js_object(js_tag_object),
            RO_ATTRIBUTES,
        );
        // Set up the runtime exception constructor.
        let exception_constructor =
            install_constructor_func(isolate, webassembly, c"Exception".as_ptr(), builtin::WebAssemblyException, 2);
        let exception_proto = setup_constructor(
            isolate,
            exception_constructor,
            ContextField::WASM_EXCEPTION_CONSTRUCTOR_INDEX,
            instance_types::WASM_EXCEPTION_PACKAGE_TYPE,
            WasmExceptionPackage::SIZE,
            c"WebAssembly.Exception".as_ptr(),
            WasmExceptionPackage::IN_OBJECT_FIELD_COUNT as i32,
        );
        install_func(
            isolate,
            exception_proto,
            c"getArg".as_ptr(),
            Some(web_assembly_exception_get_arg),
            2,
            SideEffectType::HasSideEffect,
        );
        install_func(
            isolate,
            exception_proto,
            c"is".as_ptr(),
            Some(web_assembly_exception_is),
            1,
            SideEffectType::HasSideEffect,
        );
        install_getter(isolate, exception_proto, c"stack".as_ptr(), Some(web_assembly_exception_get_stack));
        let initial_map = DirectHandle::<Map>::with_object(
            JSFunction::initial_map(exception_constructor.arrow().arrow().arrow()),
            isolate,
        );
        Map::ensure_descriptor_slack(isolate, initial_map, 2);
        let mut d = Descriptor::data_field_isolate(
            isolate,
            DirectHandle::<Name>::from_handle_symbol(FactoryBase::<Factory>::wasm_exception_tag_symbol::<Isolate>(
                f as *mut FactoryBase<Factory>,
            )),
            Map::get_in_object_property_offset(
                initial_map.arrow().arrow().arrow(),
                WasmExceptionPackage::TAG_INDEX as i32,
            ),
            DONT_ENUM,
            Representation::tagged(),
            true,
        );
        Map::append_descriptor(initial_map.arrow().arrow().arrow(), isolate, &raw mut d);
        let mut d = Descriptor::data_field_isolate(
            isolate,
            DirectHandle::<Name>::from_handle_symbol(FactoryBase::<Factory>::wasm_exception_values_symbol::<Isolate>(
                f as *mut FactoryBase<Factory>,
            )),
            Map::get_in_object_property_offset(
                initial_map.arrow().arrow().arrow(),
                WasmExceptionPackage::VALUES_INDEX as i32,
            ),
            DONT_ENUM,
            Representation::tagged(),
            true,
        );
        Map::append_descriptor(initial_map.arrow().arrow().arrow(), isolate, &raw mut d);
        // By default, make all exported functions an instance of {Function}.
        let function_map = DirectHandle::<Map>::from_handle(Isolate::function_without_prototype_map(isolate));
        contexts::Context::set_wasm_exported_function_map(
            native_context.arrow().arrow().arrow() as *mut contexts::Context,
            function_map.deref(),
        );
        // Setup errors.
        install_error(
            isolate,
            webassembly,
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::compile_error_string::<
                Isolate,
            >(f as *mut FactoryBase<Factory>)),
            ContextField::WASM_COMPILE_ERROR_FUNCTION_INDEX as i32,
            builtin::ErrorConstructor,
            1,
        );
        install_error(
            isolate,
            webassembly,
            DirectHandle::<String>::from_handle_internalized_string(
                FactoryBase::<Factory>::link_error_string::<Isolate>(f as *mut FactoryBase<Factory>),
            ),
            ContextField::WASM_LINK_ERROR_FUNCTION_INDEX as i32,
            builtin::ErrorConstructor,
            1,
        );
        install_error(
            isolate,
            webassembly,
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::runtime_error_string::<
                Isolate,
            >(f as *mut FactoryBase<Factory>)),
            ContextField::WASM_RUNTIME_ERROR_FUNCTION_INDEX as i32,
            builtin::ErrorConstructor,
            1,
        );
    }
}

pub const RO_ATTRIBUTES: PropertyAttributes = DONT_ENUM | READ_ONLY;

/// Note the canonical_type_index is reset in WasmJs::install s.t.
/// type_canonicalizer bookkeeping remains valid.
pub const INITIAL_CANONICAL_TYPE_INDEX: CanonicalTypeIndex = CanonicalTypeIndex { base: TypeIndex { index: 0 } };

impl WasmJs {
    pub unsafe fn install_module(isolate: *mut Isolate, webassembly: DirectHandle<JSObject>) {
        let global = DirectHandle::<JSGlobalObject>::from_handle(Isolate::global_object(isolate));
        let native_context = DirectHandle::<NativeContext>::with_object(
            JSGlobalObject::native_context(global.arrow().arrow().arrow()),
            isolate,
        );
        let module_constructor: DirectHandle<JSFunction>;
        if (*V8_FLAGS.p()).js_source_phase_imports.to_bool() {
            // Check that this is a reinstallation of the Module object.
            let name = v8_str(isolate, c"Module".as_ptr());
            check!(
                Maybe::<bool>::to_checked(&JSObject::has_real_named_property(
                    isolate,
                    webassembly,
                    DirectHandle::<Name>::from_direct_handle(name)
                )),
                c"JSObject::HasRealNamedProperty(isolate, webassembly, name).ToChecked()"
            );
            // Reinstall the Module object with AbstractModuleSource as prototype.
            module_constructor = create_constructor_func(isolate, name, builtin::WebAssemblyModule, 1);
            // WebAssembly.Module is a subclass of %AbstractModuleSource%, hence
            // Object.GetPrototypeOf(WebAssembly.Module) === %AbstractModuleSource%.
            JSObject::force_set_prototype(
                isolate,
                DirectHandle::<JSObject>::from_direct_handle_js_function(module_constructor),
                DirectHandleNullJSPrototype::from_direct_handle_js_function(direct_handle_tagged::<
                    Tagged<JSFunction>,
                    JSFunction,
                >(
                    contexts::Context::abstract_module_source_function(
                        native_context.arrow().arrow().arrow() as *const contexts::Context
                    ),
                    isolate,
                )),
            );
            JSObject::set_own_property_ignore_attributes(
                webassembly,
                DirectHandle::<Name>::from_direct_handle(name),
                DirectHandle::<Object>::from_direct_handle_js_function(module_constructor),
                DONT_ENUM,
            )
            .assert();
        } else {
            module_constructor =
                install_constructor_func(isolate, webassembly, c"Module".as_ptr(), builtin::WebAssemblyModule, 1);
        }
        let module_proto = setup_constructor(
            isolate,
            module_constructor,
            ContextField::WASM_MODULE_CONSTRUCTOR_INDEX,
            instance_types::WASM_MODULE_OBJECT_TYPE,
            WasmModuleObject::HEADER_SIZE,
            c"WebAssembly.Module".as_ptr(),
            0,
        );
        if (*V8_FLAGS.p()).js_source_phase_imports.to_bool() {
            // Object.getPrototypeOf(WebAssembly.Module.prototype) ===
            // %AbstractModuleSource.prototype%.
            JSObject::force_set_prototype(
                isolate,
                module_proto,
                DirectHandleNullJSPrototype::from_direct_handle_js_object(direct_handle_tagged::<
                    Tagged<JSObject>,
                    JSObject,
                >(
                    contexts::Context::abstract_module_source_prototype(
                        native_context.arrow().arrow().arrow() as *const contexts::Context
                    ),
                    isolate,
                )),
            );
        }
        install_func(
            isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(module_constructor),
            c"imports".as_ptr(),
            Some(web_assembly_module_imports),
            1,
            SideEffectType::HasNoSideEffect,
        );
        install_func(
            isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(module_constructor),
            c"exports".as_ptr(),
            Some(web_assembly_module_exports),
            1,
            SideEffectType::HasNoSideEffect,
        );
        install_func(
            isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(module_constructor),
            c"customSections".as_ptr(),
            Some(web_assembly_module_custom_sections),
            2,
            SideEffectType::HasNoSideEffect,
        );
    }

    pub unsafe fn install(isolate: *mut Isolate) {
        let global = DirectHandle::<JSGlobalObject>::from_handle(Isolate::global_object(isolate));
        let native_context = DirectHandle::<NativeContext>::with_object(
            JSGlobalObject::native_context(global.arrow().arrow().arrow()),
            isolate,
        );
        if contexts::Context::is_wasm_js_installed(native_context.arrow().arrow().arrow() as *const contexts::Context)
            .base
            .ne(Smi::zero().base)
        {
            return;
        }
        contexts::Context::set_is_wasm_js_installed(
            native_context.arrow().arrow().arrow() as *mut contexts::Context,
            Smi::from_int(1),
        );
        // We always use the WebAssembly object from the native context; as this code
        // is executed before any user code, this is expected to be the same as the
        // global "WebAssembly" property. But even later during execution we always
        // want to use this preallocated object instead of whatever user code
        // installed as "WebAssembly" property.
        let webassembly = DirectHandle::<JSObject>::with_object(
            contexts::Context::wasm_webassembly_object(
                native_context.arrow().arrow().arrow() as *const contexts::Context
            ),
            isolate,
        );
        if (*V8_FLAGS.p()).js_source_phase_imports.to_bool() {
            // Reinstall the Module object with the experimental interface.
            Self::install_module(isolate, webassembly);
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
        let expose_wasm = !(*V8_FLAGS.p()).jitless.to_bool()
            || (*V8_FLAGS.p()).correctness_fuzzer_suppressions.to_bool()
            || FlagValues::WASM_JITLESS.to_bool();
        if expose_wasm {
            let web_assembly_string = v8_str(isolate, c"WebAssembly".as_ptr());
            JSObject::add_property(
                isolate,
                DirectHandle::<JSObject>::from_direct_handle_js_global_object(global),
                DirectHandle::<Name>::from_direct_handle(web_assembly_string),
                DirectHandle::<Object>::from_direct_handle_js_object(webassembly),
                DONT_ENUM,
            );
        }
        // Reset the JSTag's canonical_type_index based on this Isolate's
        // type_canonicalizer.
        let js_tag_object = DirectHandle::<WasmTagObject>::with_object(
            cast::<Tagged<JSObject>, Tagged<WasmTagObject>, WasmTagObject, JSObject>(contexts::Context::wasm_js_tag(
                native_context.arrow().arrow().arrow() as *const contexts::Context,
            )),
            isolate,
        );
        WasmTagObject::set_canonical_type_index(
            js_tag_object.arrow().arrow().arrow(),
            TypeCanonicalizer::add_recursive_group(
                WasmEngine::type_canonicalizer(get_wasm_engine()),
                WASM_EXCEPTION_TAG_SIGNATURE.p(),
            )
            .base
            .index as i32,
        );
        if (*V8_FLAGS.p()).wasm_test_streaming.to_bool() {
            Isolate::set_wasm_streaming_callback(isolate, Some(wasm_streaming_callback_for_testing));
        }
        if !Isolate::wasm_streaming_callback(isolate).is_none() {
            install_func(
                isolate,
                webassembly,
                c"compileStreaming".as_ptr(),
                Some(web_assembly_compile_streaming),
                1,
                SideEffectType::HasSideEffect,
            );
            install_func(
                isolate,
                webassembly,
                c"instantiateStreaming".as_ptr(),
                Some(web_assembly_instantiate_streaming),
                1,
                SideEffectType::HasSideEffect,
            );
        }
        // The native_context is not set up completely yet. That's why we cannot use
        // {WasmEnabledFeatures::from_isolate} and have to use
        // {WasmEnabledFeatures::from_flags} instead.
        let enabled_features = WasmEnabledFeatures::from_flags();
        if enabled_features.has_memory_control() {
            Self::install_memory_control(isolate, native_context, webassembly);
        }
        // Initialize and install JSPI feature.
        // JSPI is not supported by Wasm interpreter.
        if !FlagValues::WASM_JITLESS.to_bool() {
            check!(
                contexts::Context::is_wasm_jspi_installed(
                    native_context.arrow().arrow().arrow() as *const contexts::Context
                )
                .base
                .eq(Smi::zero().base),
                c"native_context->is_wasm_jspi_installed() == Smi::zero()"
            );
            Isolate::wasm_init_jspi_feature(isolate);
            Self::install_js_promise_integration(isolate, webassembly);
            contexts::Context::set_is_wasm_jspi_installed(
                native_context.arrow().arrow().arrow() as *mut contexts::Context,
                Smi::from_int(1),
            );
        }
    }

    pub unsafe fn install_conditional_features(isolate: *mut Isolate, context: DirectHandle<NativeContext>) {
        let webassembly = DirectHandle::<JSObject>::with_object(
            contexts::Context::wasm_webassembly_object(context.arrow().arrow().arrow() as *const contexts::Context),
            isolate,
        );
        if !Map::is_extensible(HeapObject::map(webassembly.arrow().arrow().arrow() as *const HeapObject).arrow()) {
            return;
        }
        if Map::is_access_check_needed(
            HeapObject::map(webassembly.arrow().arrow().arrow() as *const HeapObject).arrow(),
        ) {
            return;
        }
        // If you need to install some optional features, follow the pattern:
        //
        // if (isolate->IsMyWasmFeatureEnabled(context)) {
        //   DirectHandle<String> feature = isolate->factory()->...;
        //   if (!JSObject::has_real_named_property(isolate, webassembly, feature)
        //            .from_maybe(true)) {
        //     InstallFeature(isolate, webassembly);
        //   }
        // }

        // Install JSPI-related features.
        if !FlagValues::WASM_JITLESS.to_bool() {
            if contexts::Context::is_wasm_jspi_installed(context.arrow().arrow().arrow() as *const contexts::Context)
                .base
                .eq(Smi::zero().base)
            {
                Isolate::wasm_init_jspi_feature(isolate);
                if Self::install_js_promise_integration(isolate, webassembly) {
                    contexts::Context::set_is_wasm_jspi_installed(
                        context.arrow().arrow().arrow() as *mut contexts::Context,
                        Smi::from_int(1),
                    );
                }
            }
        }
    }

    /// static
    /// Return true if this call results in JSPI being installed.
    pub unsafe fn install_js_promise_integration(isolate: *mut Isolate, webassembly: DirectHandle<JSObject>) -> bool {
        let suspender_string = v8_str(isolate, c"Suspender".as_ptr());
        if JSObject::has_real_named_property(
            isolate,
            webassembly,
            DirectHandle::<Name>::from_direct_handle(suspender_string),
        )
        .from_maybe(&true)
        {
            return false;
        }
        let suspending_string = v8_str(isolate, c"Suspending".as_ptr());
        if JSObject::has_real_named_property(
            isolate,
            webassembly,
            DirectHandle::<Name>::from_direct_handle(suspending_string),
        )
        .from_maybe(&true)
        {
            return false;
        }
        let promising_string = v8_str(isolate, c"promising".as_ptr());
        if JSObject::has_real_named_property(
            isolate,
            webassembly,
            DirectHandle::<Name>::from_direct_handle(promising_string),
        )
        .from_maybe(&true)
        {
            return false;
        }
        let suspend_error_string = v8_str(isolate, c"SuspendError".as_ptr());
        if JSObject::has_real_named_property(
            isolate,
            webassembly,
            DirectHandle::<Name>::from_direct_handle(suspend_error_string),
        )
        .from_maybe(&true)
        {
            return false;
        }
        let suspending_constructor =
            install_constructor_func(isolate, webassembly, c"Suspending".as_ptr(), builtin::WebAssemblySuspending, 1);
        setup_constructor(
            isolate,
            suspending_constructor,
            ContextField::WASM_SUSPENDING_CONSTRUCTOR_INDEX,
            instance_types::WASM_SUSPENDING_OBJECT_TYPE,
            WasmSuspendingObject::HEADER_SIZE,
            c"WebAssembly.Suspending".as_ptr(),
            0,
        );
        install_func(
            isolate,
            webassembly,
            c"promising".as_ptr(),
            Some(web_assembly_promising),
            1,
            SideEffectType::HasSideEffect,
        );
        install_error(
            isolate,
            webassembly,
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::suspend_error_string::<
                Isolate,
            >(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            )),
            ContextField::WASM_SUSPEND_ERROR_FUNCTION_INDEX as i32,
            builtin::ErrorConstructor,
            1,
        );
        true
    }

    pub unsafe fn install_memory_control(
        isolate: *mut Isolate,
        context: DirectHandle<NativeContext>,
        webassembly: DirectHandle<JSObject>,
    ) {
        let v8_isolate = isolate as *mut v8_isolate::Isolate;
        let constructor_template = FunctionTemplate::make(
            v8_isolate,
            Some(web_assembly_memory_map_descriptor),
            Local::<Data>::new(),
            Local::<v8_template::Signature>::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        let templ =
            FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(&raw const constructor_template));
        let signature = v8_template::Signature::make(v8_isolate, constructor_template);
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const templ) as *mut Template,
            v8_isolate,
            c"map".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                v8_isolate,
                Some(web_assembly_memory_map_descriptor_map),
                Local::<Data>::from_local_value(Local::<Value>::new()),
                signature,
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            v8_object::NONE,
        );
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const templ) as *mut Template,
            v8_isolate,
            c"unmap".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                v8_isolate,
                Some(web_assembly_memory_map_descriptor_unmap),
                Local::<Data>::from_local_value(Local::<Value>::new()),
                signature,
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            v8_object::NONE,
        );
        contexts::Context::set_wasm_memory_map_descriptor_template(
            context.arrow().arrow().arrow() as *mut contexts::Context,
            Utils::open_direct_handle_object_template(Local::<ObjectTemplate>::deref(&raw const templ)).deref(),
        );
        let constructor_info = Utils::open_direct_handle_function_template(Local::<FunctionTemplate>::deref(
            &raw const constructor_template,
        ));
        let name = v8_str(isolate, c"MemoryMapDescriptor".as_ptr());
        let constructor_handle = DirectHandle::<JSFunction>::from_handle(
            ApiNatives::instantiate_function(
                isolate,
                constructor_info,
                MaybeDirectHandle::<Name>::from_direct_handle_string(name),
            )
            .to_handle_checked(),
        );
        JSObject::add_property_str(
            isolate,
            webassembly,
            c"MemoryMapDescriptor".as_ptr(),
            DirectHandle::<Object>::from_direct_handle_js_function(constructor_handle),
            DONT_ENUM,
        );
        contexts::Context::set_wasm_memory_map_descriptor_constructor(
            context.arrow().arrow().arrow() as *mut contexts::Context,
            constructor_handle.deref(),
        );
    }
}

pub unsafe fn compile_time_imports_from_options(
    ret: *mut CompileTimeImports,
    options: *const WasmModuleObjectCompileOptions,
) {
    CompileTimeImports::construct(ret);
    let _result = rt::guard(ret);
    if ((*options).builtins & CompileOptionsBuiltins::JS_STRING as i32) != 0 {
        CompileTimeImports::add(ret, CompileTimeImport::JsString);
    }
    if !(*options).imported_string_constants_module.is_null() {
        <basic_string<i8>>::assign_str_2(
            CompileTimeImports::constants_module(ret),
            (*options).imported_string_constants_module,
        );
        CompileTimeImports::add(ret, CompileTimeImport::StringConstants);
    }
    core::mem::forget(_result);
}

impl WasmJs {
    pub unsafe fn compile_time_imports_from_argument(
        ret: *mut CompileTimeImports,
        arg: DirectHandle<Object>,
        isolate: *mut Isolate,
        enabled_features: WasmEnabledFeatures,
    ) {
        rt::object!(result = CompileTimeImports::construct());
        if !is_js_receiver(arg.deref_object()) {
            CompileTimeImports::construct_move(ret, result);
            return;
        }
        let receiver = cast::<DirectHandle<Object>, DirectHandle<JSReceiver>, JSReceiver, Object>(arg);
        // ==================== Builtins ====================
        let mut builtins = DirectHandle::<UnionHeapNumberBigInt>::new();
        if !cast::<MaybeHandle<Object>, MaybeHandle<UnionHeapNumberBigInt>, UnionHeapNumberBigInt, Object>(
            JSReceiver::get_property_str(isolate, receiver, c"builtins".as_ptr()),
        )
        .to_direct_handle(&raw mut builtins)
        {
            CompileTimeImports::construct(ret);
            return;
        }
        if is_js_receiver(builtins.deref_3().base) {
            let mut length_obj = DirectHandle::<Object>::new();
            if !Object::get_length_from_array_like(isolate, cast::<DirectHandle<UnionHeapNumberBigInt>, DirectHandle<JSReceiver>, JSReceiver, UnionHeapNumberBigInt>(builtins)).to(&raw mut length_obj) {
                CompileTimeImports::construct(ret);
                return;
            }
            let raw_length = Object::number_value_object(length_obj.deref_object());
            // Technically we should probably iterate up to 2^53-1 if {length_obj} says
            // so, but lengths above 2^32 probably don't happen in practice (and would
            // be very slow if they do), so just use a saturating to-uint32 conversion
            // for simplicity.
            let len: u32 = if raw_length >= MAX_UINT32 as f64 { MAX_UINT32 } else { rt::f64_to_u32(raw_length) };
            for i in 0..len {
                rt::local!(
                    it = LookupIterator::construct_with_index(
                        isolate,
                        builtins,
                        i as usize,
                        LookupIteratorConfiguration::DEFAULT
                    )
                );
                let maybe_found = JSReceiver::has_property(it);
                if maybe_found.is_empty() {
                    CompileTimeImports::construct(ret);
                    return;
                }
                if !Maybe::<bool>::from_just(&raw const maybe_found) {
                    continue;
                }
                let mut value = DirectHandle::<Object>::new();
                if !Object::get_property(it, false).to_direct_handle(&raw mut value) {
                    CompileTimeImports::construct(ret);
                    return;
                }
                if is_string(value.deref_object()) {
                    let builtin = cast::<TaggedObject, Tagged<String>, String, Object>(value.deref_object());
                    if String::is_equal_to_string_view::<{ EqualityType::WholeString as i32 }>(
                        builtin.arrow(),
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"js-string".as_ptr(),
                            __size: 9,
                            _of: std::marker::PhantomData,
                        },
                    ) {
                        CompileTimeImports::add(result, CompileTimeImport::JsString);
                        continue;
                    }
                    if enabled_features.has_imported_strings_utf8() {
                        if String::is_equal_to_string_view::<{ EqualityType::WholeString as i32 }>(
                            builtin.arrow(),
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"text-encoder".as_ptr(),
                                __size: 12,
                                _of: std::marker::PhantomData,
                            },
                        ) {
                            CompileTimeImports::add(result, CompileTimeImport::TextEncoder);
                            continue;
                        }
                        if String::is_equal_to_string_view::<{ EqualityType::WholeString as i32 }>(
                            builtin.arrow(),
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"text-decoder".as_ptr(),
                                __size: 12,
                                _of: std::marker::PhantomData,
                            },
                        ) {
                            CompileTimeImports::add(result, CompileTimeImport::TextDecoder);
                            continue;
                        }
                    }
                    if enabled_features.has_custom_descriptors() && (*V8_FLAGS.p()).wasm_js_interop.to_bool() {
                        if String::is_equal_to_string_view::<{ EqualityType::WholeString as i32 }>(
                            builtin.arrow(),
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"js-prototypes".as_ptr(),
                                __size: 13,
                                _of: std::marker::PhantomData,
                            },
                        ) {
                            CompileTimeImports::add(result, CompileTimeImport::JsPrototypes);
                        }
                    }
                }
            }
        }
        // ==================== String constants ====================
        let imported_string_constants = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
            Isolate::factory(isolate),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"importedStringConstants".as_ptr(),
                __size: 23,
                _of: std::marker::PhantomData,
            },
        ));
        if JSReceiver::has_property_isolate(
            isolate,
            receiver,
            DirectHandle::<Name>::from_direct_handle(imported_string_constants),
        )
        .from_maybe(&false)
        {
            let mut constants_value = DirectHandle::<Object>::new();
            if !JSReceiver::get_property(
                isolate,
                receiver,
                DirectHandle::<Name>::from_direct_handle(imported_string_constants),
            )
            .to_direct_handle(&raw mut constants_value)
            {
                CompileTimeImports::construct(ret);
                return;
            }
            if is_string(constants_value.deref_object()) {
                to_utf8_lossy(
                    isolate,
                    cast::<DirectHandle<Object>, DirectHandle<String>, String, Object>(constants_value),
                    CompileTimeImports::constants_module(result),
                );
                CompileTimeImports::add(result, CompileTimeImport::StringConstants);
            }
        }
        CompileTimeImports::construct_move(ret, result);
    }
}

pub unsafe fn start_streaming_for_testing(
    isolate: *mut Isolate,
    mut resolver: shared_ptr<CompilationResultResolver>,
) -> UniquePtrWasmStreaming {
    let _resolver = rt::guard(&raw mut resolver);
    {
        rt::temp!(t, CompileTimeImports);
        rt::temp!(t_2, UniquePtrWasmStreamingImpl);
        *t_2.p() = make_unique_wasm_streaming_impl_i8(
            isolate,
            rt::literal(b"StartStreamingForTesting\0"),
            {
                CompileTimeImports::construct(t.p());
                t.live()
            },
            &raw mut resolver,
        );
        make_unique_with_args_move_2::<UniquePtrWasmStreamingImpl, WasmStreaming>(t_2.live())
    }
}
