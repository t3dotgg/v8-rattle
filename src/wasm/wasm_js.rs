// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-js.cc, src/wasm/wasm-js.h

use std::ptr;
use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::include::{v8_isolate, v8_local_handle, v8_object, v8_primitive, v8_wasm};
use crate::include::v8_callbacks::WasmAsyncSuccess;
use crate::include::v8_context::Context;
use crate::include::v8_data::{Data, FixedArray};
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::{FunctionCallbackInfo, ReturnValue};
use crate::include::v8_isolate::UseCounterFeature;
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_maybe::{New, NewWithZone};
use crate::include::v8_object::SideEffectType;
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_promise::PromiseResolver;
use crate::include::v8_template::{ConstructorBehavior, FunctionTemplate, Signature};
use crate::include::v8_value::Value;
use crate::include::v8_wasm::{
    CompileOptionsBuiltins, CompiledWasmModule, ModuleCachingInterface, WasmModuleCompilation,
    WasmModuleObjectCompileOptions, WasmStreaming,
};
use crate::lib::atomic::MEMORY_ORDER_SEQ_CST;
use crate::lib::functional::{__policy_storage, function};
use crate::lib::math::isfinite_f64;
use crate::lib::memory::{
    allocator, default_delete, make_shared, make_shared_with_3_args, make_shared_with_4_args, make_shared_with_arg,
    shared_ptr, unique_ptr,
};
use crate::lib::optional::{NULLOPT, optional_2, optional_3};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tuple::tuple;
use crate::lib::utility::pair;
use crate::lib::variant::VariantWasmModuleObject;
use crate::lib::vector::vector;
use crate::src::api::api::Utils;
use crate::src::api::api_arguments::FunctionCallbackArguments;
use crate::src::api::api_natives::ApiNatives;
use crate::src::base::atomicops::relaxed_memcpy;
use crate::src::base::logging::{check, check_3, unreachable, v8_fatal};
use crate::src::base::macros::bit_cast;
use crate::src::base::strong_alias::{ResizableFlag, SharedFlag};
use crate::src::base::thread_id::ThreadId;
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::vector::{Vector, vector_of_with_size};
use crate::src::builtins::builtins::{Builtin, CppBuiltin};
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::codegen::signature::FunctionSig;
use crate::src::common::globals::{
    AllocationHint, AllocationType, DONT_ADAPT, LanguageMode, MAX_INT, MAX_UINT32, MAX_UINT64, NewJSObjectType,
};
use crate::src::copies::base::logging::cmp_eq_impl_lhs_thread_id;
use crate::src::copies::lib::memory::{
    make_unique_instantiate_bytes_result_resolver, make_unique_with_args_wasm_module_compilation_impl,
    make_unique_with_args_wasm_streaming, make_unique_with_args_wasm_streaming_impl_i8,
    make_unique_with_args_wasm_streaming_impl_str,
};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::{ErrorUtils, FrameSkipMode};
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, Handle_2, direct_handle_tagged};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle};
use crate::src::heap::factory::JSFunctionBuilder;
use crate::src::init::bootstrapper::install_error;
use crate::src::numbers::conversions::{double_to_float32, number_to_int32};
use crate::src::objects::{contexts, fixed_array};
use crate::src::objects::backing_store::{BackingStore, GrowMode};
use crate::src::objects::bigint::BigInt;
use crate::src::objects::casting::{CastTraitsImpl, cast, try_cast, try_cast_direct_handle, try_cast_object};
use crate::src::objects::contexts::{ContextField, NativeContext};
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::fixed_array::DEFAULT_MODE;
use crate::src::objects::function_kind::FunctionKind;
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
use crate::src::objects::objects::{
    CastTraitsJSArrayBuffer, CastTraitsJSReceiver, CastTraitsJSTypedArray, CastTraitsWasmModuleObject, Object,
    WriteBarrierMode, is_callable,
};
use crate::src::objects::oddball_predicates::{is_null_or_undefined, is_undefined, is_undefined_object};
use crate::src::objects::property::Descriptor;
use crate::src::objects::property_details::{DONT_ENUM, NONE, PropertyAttributes, READ_ONLY, Representation};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{EqualityType, String};
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedUnion};
use crate::src::objects::templates::FunctionTemplateInfo;
use crate::src::objects::union::{JSAny, Number};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::runtime::runtime_wasm::to_utf8_lossy;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::wasm::canonical_types::get_type_canonicalizer;
use crate::src::wasm::streaming_decoder::StreamingDecoder;
use crate::src::wasm::value_type::{
    CanonicalSig, CanonicalTypeIndex, CanonicalValueType, RefTypeKind, TypeIndex, ValueKind, ValueType, ValueTypeBase,
    WASM_ANY_REF, WASM_ARRAY_REF, WASM_EQ_REF, WASM_EXN_REF, WASM_EXTERN_REF, WASM_F32, WASM_F64, WASM_FUNC_REF,
    WASM_I31_REF, WASM_I32, WASM_I64, WASM_S128, WASM_STRING_REF, WASM_STRUCT_REF, WASM_VOID, generic_kind,
};
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_constants::WASM_PAGE_SIZE;
use crate::src::wasm::wasm_engine::{
    CompilationResultResolver, InstantiationResultResolver, get_wasm_engine, max_module_size, max_table_init_entries,
    max_table_size,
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
    WasmSuspendingObject, WasmTableObject, WasmTagObject, decode_i32_exception_value, decode_i64_exception_value,
    encode_i32_exception_value, encode_i64_exception_value, js_to_wasm_object, js_to_wasm_object_wasm_module,
    new_promising_wasm_function, wasm_to_js_object,
};
use crate::src::wasm::wasm_result::ErrorThrower;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{
    src::api::api::validate_callback_info_value, src::objects::heap_object::is_context_heap_object,
    src::objects::heap_object::is_wasm_exception_tag,
};

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn web_assembly_compile_plain(p0: *const FunctionCallbackInfo<Value>) { web_assembly_compile(Ptr::new(p0)) }

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn web_assembly_exception_get_arg_plain(p0: *const FunctionCallbackInfo<Value>) {
    web_assembly_exception_get_arg(Ptr::new(p0))
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn web_assembly_exception_get_stack_plain(p0: *const FunctionCallbackInfo<Value>) {
    web_assembly_exception_get_stack(Ptr::new(p0))
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn web_assembly_exception_is_plain(p0: *const FunctionCallbackInfo<Value>) {
    web_assembly_exception_is(Ptr::new(p0))
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn web_assembly_global_get_value_plain(p0: *const FunctionCallbackInfo<Value>) {
    web_assembly_global_get_value(Ptr::new(p0))
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn web_assembly_global_set_value_plain(p0: *const FunctionCallbackInfo<Value>) {
    web_assembly_global_set_value(Ptr::new(p0))
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn web_assembly_global_value_of_plain(p0: *const FunctionCallbackInfo<Value>) {
    web_assembly_global_value_of(Ptr::new(p0))
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn web_assembly_instance_get_exports_plain(p0: *const FunctionCallbackInfo<Value>) {
    web_assembly_instance_get_exports(Ptr::new(p0))
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn web_assembly_instantiate_plain(p0: *const FunctionCallbackInfo<Value>) {
    web_assembly_instantiate(Ptr::new(p0))
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn web_assembly_memory_get_buffer_plain(p0: *const FunctionCallbackInfo<Value>) {
    web_assembly_memory_get_buffer(Ptr::new(p0))
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn web_assembly_memory_grow_plain(p0: *const FunctionCallbackInfo<Value>) {
    web_assembly_memory_grow(Ptr::new(p0))
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn web_assembly_memory_map_descriptor_plain(p0: *const FunctionCallbackInfo<Value>) {
    web_assembly_memory_map_descriptor(Ptr::new(p0))
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn web_assembly_memory_map_descriptor_map_plain(p0: *const FunctionCallbackInfo<Value>) {
    web_assembly_memory_map_descriptor_map(Ptr::new(p0))
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn web_assembly_memory_map_descriptor_unmap_plain(p0: *const FunctionCallbackInfo<Value>) {
    web_assembly_memory_map_descriptor_unmap(Ptr::new(p0))
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn web_assembly_memory_to_fixed_length_buffer_plain(p0: *const FunctionCallbackInfo<Value>) {
    web_assembly_memory_to_fixed_length_buffer(Ptr::new(p0))
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn web_assembly_memory_to_resizable_buffer_plain(p0: *const FunctionCallbackInfo<Value>) {
    web_assembly_memory_to_resizable_buffer(Ptr::new(p0))
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn web_assembly_module_custom_sections_plain(p0: *const FunctionCallbackInfo<Value>) {
    web_assembly_module_custom_sections(Ptr::new(p0))
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn web_assembly_module_exports_plain(p0: *const FunctionCallbackInfo<Value>) {
    web_assembly_module_exports(Ptr::new(p0))
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn web_assembly_module_imports_plain(p0: *const FunctionCallbackInfo<Value>) {
    web_assembly_module_imports(Ptr::new(p0))
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn web_assembly_table_get_plain(p0: *const FunctionCallbackInfo<Value>) {
    web_assembly_table_get(Ptr::new(p0))
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn web_assembly_table_get_length_plain(p0: *const FunctionCallbackInfo<Value>) {
    web_assembly_table_get_length(Ptr::new(p0))
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn web_assembly_table_grow_plain(p0: *const FunctionCallbackInfo<Value>) {
    web_assembly_table_grow(Ptr::new(p0))
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn web_assembly_table_set_plain(p0: *const FunctionCallbackInfo<Value>) {
    web_assembly_table_set(Ptr::new(p0))
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn web_assembly_validate_plain(p0: *const FunctionCallbackInfo<Value>) {
    web_assembly_validate(Ptr::new(p0))
}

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
    pub i_isolate: Ptr<Isolate>,
    pub streaming_decoder: shared_ptr<StreamingDecoder>,
    pub resolver: shared_ptr<CompilationResultResolver>,
}

impl WasmStreamingImpl {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.resolver.destroy();
        self.streaming_decoder.destroy();
    }

    #[inline]
    pub unsafe fn new(
        isolate: Ptr<Isolate>,
        api_method_name: Ptr<i8>,
        compile_imports: Ptr<CompileTimeImports>,
        mut resolver: shared_ptr<CompilationResultResolver>,
    ) -> Self {
        let _resolver = rt::guard(resolver.p());
        let mut this = Self {
            i_isolate: isolate,
            streaming_decoder: rt::room!(shared_ptr<StreamingDecoder>),
            resolver: rt::room!(shared_ptr<CompilationResultResolver>),
        };
        this.streaming_decoder = {
            rt::temp!(t, CompileTimeImports);
            get_wasm_engine().start_streaming_compilation(
                WasmEnabledFeatures::from_isolate(this.i_isolate),
                {
                    t.p().construct_move(compile_imports);
                    t.live()
                },
                api_method_name,
                shared_ptr::new_copy(resolver),
            )
        };
        this.resolver = shared_ptr::new_move(resolver.p());
        this.streaming_decoder.initialize_isolate_specific_info(isolate);
        this
    }

    #[inline]
    pub unsafe fn on_bytes_received(&self, bytes: Ptr<u8>, size: usize) {
        self.streaming_decoder.on_bytes_received(vector_of_with_size(bytes, size));
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn finish(&self, caching_callback: Ptr<function<*const __policy_storage, *mut ModuleCachingInterface>>) {
        // Finish can only be called on the main thread of the isolate.
        let _cmp = cmp_eq_impl_lhs_thread_id(self.i_isolate.thread_id(), ThreadId::current());
        rt::check!(_cmp, v8_fatal, c"i_isolate_->thread_id() == base::ThreadId::Current()");
        // Hold a local reference in case the embedder destroys `WasmStreaming`
        // inside `caching_callback`.
        rt::scoped!(shared_ptr<StreamingDecoder>, streaming_decoder = shared_ptr::new_copy(self.streaming_decoder));
        streaming_decoder.finish(caching_callback, false);
    }

    #[inline]
    pub unsafe fn abort(&self, exception: MaybeHandle<JSAny>) {
        let _scope = rt::scoped(HandleScope::new(self.i_isolate));
        self.streaming_decoder.abort();
        // If no exception value is provided, we do not reject the promise. This can
        // happen when streaming compilation gets aborted when no script execution
        // is allowed anymore, e.g. when a browser tab gets refreshed.
        if exception.is_null() {
            return;
        }
        self.resolver.on_compilation_failed(DirectHandle::from_handle(exception.to_handle_checked_2()));
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn set_more_functions_can_be_serialized_callback(
        &self,
        callback: Ptr<function<*const __policy_storage, *mut CompiledWasmModule>>,
    ) {
        rt::temp!(t, WasmStreamingImplSetMoreFunctionsCanBeSerializedCallbackClosure);
        rt::temp!(t_2, function<*const __policy_storage, *const shared_ptr<NativeModule>>);
        self.streaming_decoder.set_more_functions_can_be_serialized_callback({
            *t.p().m() = WasmStreamingImplSetMoreFunctionsCanBeSerializedCallbackClosure { callback: function::new_move(callback), url: self.streaming_decoder.shared_url() };
            t_2.p().construct_2::<WasmStreamingImplSetMoreFunctionsCanBeSerializedCallbackClosure, Ptr<WasmStreamingImplSetMoreFunctionsCanBeSerializedCallbackClosure>>(t.live());
            t_2.live()
        });
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingImplSetMoreFunctionsCanBeSerializedCallbackClosure {
    pub callback: function<*const __policy_storage, *mut CompiledWasmModule>,
    pub url: shared_ptr<string>,
}

impl WasmStreamingImplSetMoreFunctionsCanBeSerializedCallbackClosure {
    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self { callback: function::new_move(other.callback.p()), url: shared_ptr::new_move(other.url.p()) }
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self { callback: function::new_copy(other.callback.p()), url: shared_ptr::new_copy(other.url) }
    }

    #[inline]
    pub unsafe fn call(&self, native_module: shared_ptr<NativeModule>) {
        let a = shared_ptr::new_copy(native_module);
        rt::scoped!(string, t = string::new_copy(self.url.deref()));
        rt::object!(t_2 = CompiledWasmModule::construct(a, t.p()));
        self.callback.call(t_2);
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.url.destroy();
        self.callback.destroy();
    }
}

impl rt::Destroy for WasmStreamingImplSetMoreFunctionsCanBeSerializedCallbackClosure {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmStreamingImplSetMoreFunctionsCanBeSerializedCallbackClosure) {
        WasmStreamingImplSetMoreFunctionsCanBeSerializedCallbackClosure::destroy(&*this)
    }
}

impl WasmStreamingImpl {
    #[inline]
    pub unsafe fn set_has_compiled_module_bytes(&self) { self.streaming_decoder.set_has_compiled_module_bytes(); }

    #[inline]
    pub unsafe fn set_url(&self, url: string_view) { self.streaming_decoder.set_url(url); }
}

rt::forward!(WasmStreamingImplSetMoreFunctionsCanBeSerializedCallbackClosure as NewWithZone<Ptr<WasmStreamingImplSetMoreFunctionsCanBeSerializedCallbackClosure>, false, (), (), (), false>: new(other: Ptr<WasmStreamingImplSetMoreFunctionsCanBeSerializedCallbackClosure>) -> Self = Self::new_copy);

impl WasmStreaming {
    pub unsafe fn construct(&self, mut impl_: unique_ptr<WasmStreamingImpl, default_delete<WasmStreamingImpl>>) {
        let _impl = rt::guard(impl_.p());
        self.m().impl_ = unique_ptr::new_move(impl_.p());
    }

    /// The destructor is defined here because we have a unique_ptr with forward
    /// declaration.
    pub unsafe fn destroy(&self) { self.impl_.destroy::<(), (), (), ()>(); }

    /// Pass a new chunk of bytes to WebAssembly streaming compilation.
    /// The buffer passed into {on_bytes_received} is owned by the caller.
    pub unsafe fn on_bytes_received(&self, bytes: Ptr<u8>, size: usize) { self.impl_.on_bytes_received(bytes, size); }

    #[cfg(not(feature = "libv8.so"))]
    /// {Finish} should be called after all received bytes where passed to
    /// {on_bytes_received} to tell V8 that there will be no more bytes. {Finish}
    /// must not be called after {Abort} has been called already.
    /// If {set_has_compiled_module_bytes()} was called before, a {caching_callback}
    /// can be passed which can inspect the full received wire bytes and set cached
    /// module bytes which will be deserialized then. This callback will happen
    /// synchronously within this call; the callback is not stored.
    pub unsafe fn finish(&self, caching_callback: Ptr<function<*const __policy_storage, *mut ModuleCachingInterface>>) {
        self.impl_.finish(caching_callback);
    }

    /// Abort streaming compilation. If {exception} has a value, then the promise
    /// associated with streaming compilation is rejected with that value. If
    /// {exception} does not have value, the promise does not get rejected.
    /// {Abort} must not be called repeatedly, or after {Finish}.
    pub unsafe fn abort(&self, exception: MaybeLocal<Value>) {
        let mut maybe_exception = MaybeHandle::<JSAny>::new();
        if !exception.is_empty() {
            maybe_exception = MaybeHandle::from_handle_2(cast::<JSAny, Object, _, Handle<JSAny>>(
                Utils::open_handle_data(exception.to_local_checked().deref().cast()),
            ));
        }
        self.impl_.abort(maybe_exception);
    }

    /// Mark that the embedder has (potentially) cached compiled module bytes (i.e.
    /// a serialized {CompiledWasmModule}) that could match this streaming request.
    /// This will cause V8 to skip streaming compilation.
    /// The embedder should then pass a callback to the {Finish} method to pass the
    /// serialized bytes, after potentially checking their validity against the
    /// full received wire bytes.
    pub unsafe fn set_has_compiled_module_bytes(&self) { self.impl_.set_has_compiled_module_bytes(); }

    #[cfg(not(feature = "libv8.so"))]
    /// Sets a callback which is called whenever a significant number of new
    /// functions are ready for serialization.
    pub unsafe fn set_more_functions_can_be_serialized_callback(
        &self,
        callback: Ptr<function<*const __policy_storage, *mut CompiledWasmModule>>,
    ) {
        self.impl_
            .set_more_functions_can_be_serialized_callback(Ptr::to(&mut rt::scoped(function::new_move(callback)).0));
    }

    /// Sets the UTF-8 encoded source URL for the {Script} object. This must be
    /// called before {Finish}.
    pub unsafe fn set_url(&self, url: Ptr<i8>, length: usize) {
        rt::dcheck!(0 == *url.add(length)); // {url} is null-terminated.
        self.impl_.set_url(string_view::with_value(url, length));
    }

    /// Unpacks a {WasmStreaming} object wrapped in a {CppGCManaged} for the
    /// embedder. Since the embedder is on the other side of the API, it cannot
    /// unpack the {CppGCManaged} itself.
    pub unsafe fn unpack(isolate: Ptr<v8_isolate::Isolate>, data: Local<Data>) -> shared_ptr<Self> {
        let i_isolate = isolate.cast::<Isolate>();
        let _scope = rt::scoped(HandleScope::new(i_isolate));
        let managed = cast::<CppGCManaged<Self>, Object, _, DirectHandle<CppGCManaged<Self>>>(
            Utils::open_direct_handle_data(data.deref()),
        );
        let mut streaming = managed.get::<{ TypeIdForManaged::<Self>::VALUE as u32 }>();
        let _streaming = rt::guard(streaming.p());
        managed.set_managed_object::<{ TypeIdForManaged::<Self>::VALUE as u32 }>(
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
    pub unsafe fn destroy(&self) {
        self.streaming_decoder.destroy();
        self.resolver.destroy();
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImplResolver {
    pub base: CompilationResultResolver,
    pub callback: function<*const __policy_storage, *mut VariantWasmModuleObject>,
}

rt::derives!(ImplResolver, base: CompilationResultResolver);

impl ImplResolver {
    #[inline]
    pub unsafe fn on_compilation_succeeded(&self, result: DirectHandle<WasmModuleObject>) {
        // DCHECK_NOT_NULL(callback);
        self.callback.call_2(VariantWasmModuleObject::from_0::<_, Local<v8_wasm::WasmModuleObject>>(
            Utils::to_local_wasm_module_object(result),
        ));
    }

    #[inline]
    pub unsafe fn on_compilation_failed(&self, error_reason: DirectHandle<JSAny, Handle<JSAny>>) {
        // DCHECK_NOT_NULL(callback);
        self.callback.call_2(VariantWasmModuleObject::new::<_, Local<Value>>(Utils::to_local_object(
            DirectHandle::from_direct_handle_js_any(error_reason),
        )));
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
    pub unsafe fn construct(&self, enabled_features: WasmEnabledFeatures, compile_imports: Ptr<CompileTimeImports>) {
        self.m().resolver = make_shared::<ImplResolver>();
        self.m().streaming_decoder = {
            rt::temp!(t, CompileTimeImports);
            get_wasm_engine().start_streaming_compilation(
                enabled_features,
                {
                    t.p().construct_move(compile_imports);
                    t.live()
                },
                c"WasmModuleCompilation".p(),
                shared_ptr::from_shared_ptr_copy(self.resolver),
            )
        };
    }

    #[inline]
    pub unsafe fn on_bytes_received(&self, bytes: Ptr<u8>, size: usize) {
        self.streaming_decoder.on_bytes_received(vector_of_with_size(bytes, size));
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn finish(
        &self,
        isolate: Ptr<v8_isolate::Isolate>,
        caching_callback: Ptr<function<*const __policy_storage, *mut ModuleCachingInterface>>,
        resolution_callback: Ptr<function<*const __policy_storage, *mut VariantWasmModuleObject>>,
    ) {
        // DCHECK_NULL(resolver->callback);
        self.resolver.callback.assign(resolution_callback);
        // Hold a local reference in case the embedder destroys
        // `WasmModuleCompilation` inside `caching_callback` or
        // `resolution_callback`.
        rt::scoped!(shared_ptr<StreamingDecoder>, streaming_decoder = shared_ptr::new_copy(self.streaming_decoder));
        streaming_decoder.initialize_isolate_specific_info(isolate.cast());
        // `WasmModuleCompilation` invokes a C++ callback with the compiled
        // `WasmModuleObject` without resolving JS promises or instantiating the
        // module, and Node.js (`DeserializeWasmModule`) relies on synchronous
        // completion when cached module bytes are accepted.
        streaming_decoder.finish(caching_callback, /* can_finish_synchronously= */ true);
    }

    #[inline]
    pub unsafe fn abort(&self) { self.streaming_decoder.abort(); }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn set_more_functions_can_be_serialized_callback(
        &self,
        callback: Ptr<function<*const __policy_storage, *mut CompiledWasmModule>>,
    ) {
        rt::temp!(t, ImplSetMoreFunctionsCanBeSerializedCallbackClosure);
        rt::temp!(t_2, function<*const __policy_storage, *const shared_ptr<NativeModule>>);
        self.streaming_decoder.set_more_functions_can_be_serialized_callback({
            *t.p().m() = ImplSetMoreFunctionsCanBeSerializedCallbackClosure { callback: function::new_move(callback), url: self.streaming_decoder.shared_url() };
            t_2.p().construct_2::<ImplSetMoreFunctionsCanBeSerializedCallbackClosure, Ptr<ImplSetMoreFunctionsCanBeSerializedCallbackClosure>>(t.live());
            t_2.live()
        });
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImplSetMoreFunctionsCanBeSerializedCallbackClosure {
    pub callback: function<*const __policy_storage, *mut CompiledWasmModule>,
    pub url: shared_ptr<string>,
}

impl ImplSetMoreFunctionsCanBeSerializedCallbackClosure {
    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self { callback: function::new_move(other.callback.p()), url: shared_ptr::new_move(other.url.p()) }
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self { callback: function::new_copy(other.callback.p()), url: shared_ptr::new_copy(other.url) }
    }

    #[inline]
    pub unsafe fn call(&self, native_module: shared_ptr<NativeModule>) {
        let a = shared_ptr::new_copy(native_module);
        rt::scoped!(string, t = string::new_copy(self.url.deref()));
        rt::object!(t_2 = CompiledWasmModule::construct(a, t.p()));
        self.callback.call(t_2);
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.url.destroy();
        self.callback.destroy();
    }
}

impl rt::Destroy for ImplSetMoreFunctionsCanBeSerializedCallbackClosure {
    #[inline(always)]
    unsafe fn destroy(this: *mut ImplSetMoreFunctionsCanBeSerializedCallbackClosure) {
        ImplSetMoreFunctionsCanBeSerializedCallbackClosure::destroy(&*this)
    }
}

impl WasmModuleCompilationImpl {
    #[inline]
    pub unsafe fn set_has_compiled_module_bytes(&self) { self.streaming_decoder.set_has_compiled_module_bytes(); }

    #[inline]
    pub unsafe fn set_url(&self, url: string_view) { self.streaming_decoder.set_url(url); }
}

impl ImplResolver {
    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: CompilationResultResolver::new(), callback: function::new() };
        this.vptr = Ptr::new(rt::table!(IMPL_RESOLVER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.callback.destroy();
        CompilationResultResolver::destroy(self);
    }
}

pub static IMPL_RESOLVER_VTABLE: rt::Const<(rt::VTable<ImplResolverVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ImplResolverVtable {
        on_compilation_succeeded: |p0, p1| unsafe { (*p0).on_compilation_succeeded(rt::same_bytes(p1)) },
        on_compilation_failed: |p0, p1| unsafe { (*p0).on_compilation_failed(rt::same_bytes(p1)) },
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

rt::forward!(ImplSetMoreFunctionsCanBeSerializedCallbackClosure as NewWithZone<Ptr<ImplSetMoreFunctionsCanBeSerializedCallbackClosure>, false, (), (), (), false>: new(other: Ptr<ImplSetMoreFunctionsCanBeSerializedCallbackClosure>) -> Self = Self::new_copy);
rt::forward!(ImplResolver as New: new() -> Self = Self::new);

impl WasmModuleCompilation {
    /// Start an asynchronous module compilation, applying the given compile
    /// options. This can be called on any thread. Providing
    /// {CompileOptions::source_url} is equivalent to calling {set_url}.
    /// TODO(clemensb): Add some way to pass enabled features.
    /// TODO(clemensb): Pass enabled features.
    pub unsafe fn construct(&self, options: Ptr<WasmModuleObjectCompileOptions>) {
        self.m().impl_ = {
            let a = WasmEnabledFeatures::from_flags();
            rt::object!(CompileTimeImports, t = compile_time_imports_from_options(options));
            make_unique_with_args_wasm_module_compilation_impl(a, t)
        };
        if !options.source_url.empty() {
            self.impl_.set_url(options.source_url);
        }
    }

    pub unsafe fn destroy(&self) { self.impl_.destroy::<(), (), (), ()>(); }

    /// Pass a new chunk of bytes to WebAssembly compilation.
    /// The buffer passed into {on_bytes_received} is owned by the caller and will
    /// not be accessed any more after this call returns.
    pub unsafe fn on_bytes_received(&self, bytes: Ptr<u8>, size: usize) { self.impl_.on_bytes_received(bytes, size); }

    #[cfg(not(feature = "libv8.so"))]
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
        &self,
        isolate: Ptr<v8_isolate::Isolate>,
        caching_callback: Ptr<function<*const __policy_storage, *mut ModuleCachingInterface>>,
        resolution_callback: Ptr<function<*const __policy_storage, *mut VariantWasmModuleObject>>,
    ) {
        self.impl_.finish(isolate, caching_callback, resolution_callback);
    }

    /// Abort compilation. This can be called from any thread.
    /// {Abort} must not be called repeatedly, or after {Finish}.
    pub unsafe fn abort(&self) { self.impl_.abort(); }

    /// Mark that the embedder has (potentially) cached compiled module bytes (i.e.
    /// a serialized {CompiledWasmModule}) that could match this streaming request.
    /// This will cause V8 to skip streaming compilation.
    /// The embedder should then pass a callback to the {Finish} method to pass the
    /// serialized bytes, after potentially checking their validity against the
    /// full received wire bytes.
    pub unsafe fn set_has_compiled_module_bytes(&self) { self.impl_.set_has_compiled_module_bytes(); }

    #[cfg(not(feature = "libv8.so"))]
    /// Sets a callback which is called whenever a significant number of new
    /// functions are ready for serialization.
    pub unsafe fn set_more_functions_can_be_serialized_callback(
        &self,
        callback: Ptr<function<*const __policy_storage, *mut CompiledWasmModule>>,
    ) {
        self.impl_
            .set_more_functions_can_be_serialized_callback(Ptr::to(&mut rt::scoped(function::new_move(callback)).0));
    }

    /// Sets the UTF-8 encoded source URL for the {Script} object. This must be
    /// called before {Finish}.
    pub unsafe fn set_url(&self, url: Ptr<i8>, length: usize) {
        rt::dcheck!(0 == *url.add(length)); // {url} is null-terminated.
        self.impl_.set_url(string_view::with_value(url, length));
    }
}

pub unsafe fn v8_str(isolate: Ptr<Isolate>, str_: Ptr<i8>) -> DirectHandle<String> {
    DirectHandle::from_handle(isolate.factory().new_string_from_ascii_checked(str_, AllocationType::Young))
}

pub unsafe fn get_argument_as_module(
    arg0: DirectHandle<Object, Handle<Object>>,
    thrower: Ptr<ErrorThrower>,
) -> MaybeDirectHandle<WasmModuleObject> {
    if !is_wasm_module_object(arg0.deref_object()) {
        thrower.type_error(c"Argument 0 must be a WebAssembly.Module".p(), rt::va!());
        return MaybeDirectHandle::new();
    }
    MaybeDirectHandle::from_direct_handle(cast::<WasmModuleObject, Object, _, DirectHandle<WasmModuleObject>>(arg0))
}

pub unsafe fn get_first_argument_as_module(
    info: Ptr<FunctionCallbackInfo<Value>>,
    thrower: Ptr<ErrorThrower>,
) -> MaybeDirectHandle<WasmModuleObject> {
    get_argument_as_module(Utils::open_direct_handle_data(info.index(0).deref().cast()), thrower)
}

pub unsafe fn get_argument_as_tag(
    arg0: DirectHandle<Object, Handle<Object>>,
    thrower: Ptr<ErrorThrower>,
) -> MaybeDirectHandle<WasmTagObject> {
    if !is_wasm_tag_object(arg0.deref_object()) {
        thrower.type_error(c"Argument 0 must be a WebAssembly.Tag".p(), rt::va!());
        return MaybeDirectHandle::new();
    }
    MaybeDirectHandle::from_direct_handle(cast::<WasmTagObject, Object, _, DirectHandle<WasmTagObject>>(arg0))
}

pub unsafe fn get_first_argument_as_tag(
    info: Ptr<FunctionCallbackInfo<Value>>,
    thrower: Ptr<ErrorThrower>,
) -> MaybeDirectHandle<WasmTagObject> {
    get_argument_as_tag(Utils::open_direct_handle_data(info.index(0).deref().cast()), thrower)
}

pub unsafe fn get_and_copy_argument_as_bytes(
    ret: Ptr<UniqueArray<u8>>,
    source: DirectHandle<Object, Handle<Object>>,
    max_length: usize,
    thrower: Ptr<ErrorThrower>,
) {
    let mut buffer = <Tagged<JSArrayBuffer>>::new();
    let start: Ptr<u8>;
    let length: usize;
    if try_cast::<
        JSArrayBuffer,
        Object,
        _,
        _,
        CastTraitsImpl<JSArrayBuffer>,
        CastTraitsJSArrayBuffer,
        (),
        _,
        CastTraitsJSArrayBuffer,
        (),
        _,
        _,
        _,
        _,
    >(source.deref_object(), buffer.p())
        && !*buffer.is_shared().to_ref()
    {
        // A raw array buffer was passed.
        start = buffer.backing_store().cast();
        length = buffer.get_byte_length();
    } else {
        let mut array = <Tagged<JSTypedArray>>::new();
        if try_cast::<
            JSTypedArray,
            Object,
            _,
            _,
            CastTraitsImpl<JSTypedArray>,
            CastTraitsJSTypedArray,
            (),
            _,
            CastTraitsJSTypedArray,
            (),
            _,
            _,
            _,
            _,
        >(source.deref_object(), array.p())
        {
            // A TypedArray was passed.
            start = array.data_ptr().cast();
            length = array.get_byte_length();
        } else {
            thrower.type_error(c"Argument 0 must be a buffer source".p(), rt::va!());
            *ret.m() = UniqueArray::new();
            return;
        }
    }
    rt::dcheck!(length == 0 || !start.is_null());
    if length == 0 {
        thrower.compile_error(c"BufferSource argument is empty".p(), rt::va!());
        *ret.m() = UniqueArray::new();
        return;
    }
    if length > max_length {
        // The spec requires a CompileError for implementation-defined limits, see
        // https://webassembly.github.io/spec/js-api/index.html#limits.
        thrower.compile_error(c"buffer source exceeds maximum size of %zu (is %zu)".p(), rt::va!(max_length, length));
        *ret.m() = UniqueArray::new();
        return;
    }
    // Use relaxed reads (and writes, which is unnecessary here) to avoid TSan
    // reports in case the buffer is shared and is being modified concurrently.
    rt::object!(mut result = UniqueArray::<u8>::new_for_overwrite(length));
    relaxed_memcpy(result.begin().cast(), start.cast(), length);
    ret.construct_2(result.p());
}

pub unsafe fn get_and_copy_first_argument_as_bytes(
    ret: Ptr<UniqueArray<u8>>,
    info: Ptr<FunctionCallbackInfo<Value>>,
    max_length: usize,
    thrower: Ptr<ErrorThrower>,
) {
    get_and_copy_argument_as_bytes(
        ret,
        Utils::open_direct_handle_data(info.index(0).deref().cast()),
        max_length,
        thrower,
    );
}

pub unsafe fn imports_as_maybe_receiver(ffi: DirectHandle<Object, Handle<Object>>) -> MaybeDirectHandle<JSReceiver> {
    if is_undefined_object(ffi.deref_object()) {
        return MaybeDirectHandle::new();
    }
    MaybeDirectHandle::from_direct_handle(cast::<JSReceiver, Object, _, DirectHandle<JSReceiver>>(ffi))
}

/// This class resolves the result of WebAssembly.compile. It just places the
/// compilation result in the supplied {promise}.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncCompilationResolver {
    pub base: CompilationResultResolver,
    pub finished: bool,
    pub isolate: Ptr<v8_isolate::Isolate>,
    pub context: Global<Context>,
    pub promise_resolver: Global<PromiseResolver>,
}

rt::derives!(AsyncCompilationResolver, base: CompilationResultResolver);

impl AsyncCompilationResolver {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<AsyncCompilationResolverVtable>>()).delete)(self.p().raw()) }

    #[inline(always)]
    pub unsafe fn dyn_destroy(&self) {
        ((*self.p().cast::<Ptr<AsyncCompilationResolverVtable>>()).destroy)(self.p().raw())
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(ASYNC_COMPILATION_RESOLVER_VTABLE));
        self.promise_resolver.destroy();
        self.context.destroy();
        CompilationResultResolver::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        isolate: Ptr<v8_isolate::Isolate>,
        context: Local<Context>,
        promise_resolver: Local<PromiseResolver>,
    ) {
        *self.p().cast::<CompilationResultResolver>().m() = CompilationResultResolver::new();
        self.m().vptr = Ptr::new(rt::table!(ASYNC_COMPILATION_RESOLVER_VTABLE));
        self.m().finished = false;
        self.m().isolate = isolate;
        self.m().context = Global::with_isolate(isolate, context);
        self.m().promise_resolver = Global::with_isolate(isolate, promise_resolver);
        self.context.set_weak();
        self.promise_resolver.annotate_strong_retainer(GLOBAL_PROMISE_HANDLE.p().cast());
    }

    #[inline]
    pub unsafe fn on_compilation_succeeded(&self, result: DirectHandle<WasmModuleObject>) {
        if self.finished {
            return;
        }
        self.m().finished = true;
        if self.context.is_empty() {
            return;
        }
        let callback = self.isolate.cast::<Isolate>().wasm_async_resolve_promise_callback();
        rt::check!(callback.is_some(), v8_fatal, c"callback");
        rt::known(callback)(
            self.isolate.raw(),
            rt::same_bytes(self.context.get(self.isolate)),
            rt::same_bytes(self.promise_resolver.get(self.isolate)),
            rt::same_bytes(Utils::to_local_object(cast::<Object, WasmModuleObject, _, _>(result))),
            WasmAsyncSuccess::Success as i32,
        );
    }

    #[inline]
    pub unsafe fn on_compilation_failed(&self, error_reason: DirectHandle<JSAny, Handle<JSAny>>) {
        if self.finished {
            return;
        }
        self.m().finished = true;
        if self.context.is_empty() {
            return;
        }
        let callback = self.isolate.cast::<Isolate>().wasm_async_resolve_promise_callback();
        rt::check!(callback.is_some(), v8_fatal, c"callback");
        rt::known(callback)(
            self.isolate.raw(),
            rt::same_bytes(self.context.get(self.isolate)),
            rt::same_bytes(self.promise_resolver.get(self.isolate)),
            rt::same_bytes(Utils::to_local_object(DirectHandle::from_direct_handle_js_any(error_reason))),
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
        type_info: ptr::null(),
        slots: AsyncCompilationResolverVtable {
            on_compilation_succeeded: |p0, p1| unsafe { (*p0).on_compilation_succeeded(rt::same_bytes(p1)) },
            on_compilation_failed: |p0, p1| unsafe { (*p0).on_compilation_failed(rt::same_bytes(p1)) },
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
        },
    },));

/// This class resolves the result of WebAssembly.instantiate(module, imports).
/// It just places the instantiation result in the supplied {promise}.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstantiateModuleResultResolver {
    pub base: InstantiationResultResolver,
    pub isolate: Ptr<v8_isolate::Isolate>,
    pub context: Global<Context>,
    pub promise_resolver: Global<PromiseResolver>,
}

rt::derives!(InstantiateModuleResultResolver, base: InstantiationResultResolver);

impl InstantiateModuleResultResolver {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(INSTANTIATE_MODULE_RESULT_RESOLVER_VTABLE));
        self.promise_resolver.destroy();
        self.context.destroy();
        InstantiationResultResolver::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        isolate: Ptr<v8_isolate::Isolate>,
        context: Local<Context>,
        promise_resolver: Local<PromiseResolver>,
    ) {
        *self.p().cast::<InstantiationResultResolver>().m() = InstantiationResultResolver::new();
        self.m().vptr = Ptr::new(rt::table!(INSTANTIATE_MODULE_RESULT_RESOLVER_VTABLE));
        self.m().isolate = isolate;
        self.m().context = Global::with_isolate(isolate, context);
        self.m().promise_resolver = Global::with_isolate(isolate, promise_resolver);
        self.context.set_weak();
        self.promise_resolver
            .annotate_strong_retainer(INSTANTIATE_MODULE_RESULT_RESOLVER_GLOBAL_PROMISE_HANDLE.p().cast());
    }

    #[inline]
    pub unsafe fn on_instantiation_succeeded(&self, instance: DirectHandle<WasmInstanceObject>) {
        if self.context.is_empty() {
            return;
        }
        let callback = self.isolate.cast::<Isolate>().wasm_async_resolve_promise_callback();
        rt::check!(callback.is_some(), v8_fatal, c"(callback) != nullptr");
        rt::known(callback)(
            self.isolate.raw(),
            rt::same_bytes(self.context.get(self.isolate)),
            rt::same_bytes(self.promise_resolver.get(self.isolate)),
            rt::same_bytes(Utils::to_local_object(cast::<Object, WasmInstanceObject, _, _>(instance))),
            WasmAsyncSuccess::Success as i32,
        );
    }

    #[inline]
    pub unsafe fn on_instantiation_failed(&self, error_reason: DirectHandle<JSAny, Handle<JSAny>>) {
        if self.context.is_empty() {
            return;
        }
        Self::fail_instantiation(
            self.isolate,
            self.context.get(self.isolate),
            self.promise_resolver.get(self.isolate),
            Utils::to_local_object(DirectHandle::from_direct_handle_js_any(error_reason)),
        );
    }

    #[inline]
    pub unsafe fn fail_instantiation(
        isolate: Ptr<v8_isolate::Isolate>,
        context: Local<Context>,
        promise_resolver: Local<PromiseResolver>,
        error: Local<Value>,
    ) {
        let callback = isolate.cast::<Isolate>().wasm_async_resolve_promise_callback();
        rt::check!(callback.is_some(), v8_fatal, c"(callback) != nullptr");
        rt::known(callback)(
            isolate.raw(),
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
        type_info: ptr::null(),
        slots: InstantiateModuleResultResolverVtable {
            on_instantiation_succeeded: |p0, p1| unsafe { (*p0).on_instantiation_succeeded(rt::same_bytes(p1)) },
            on_instantiation_failed: |p0, p1| unsafe { (*p0).on_instantiation_failed(rt::same_bytes(p1)) },
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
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
    pub isolate: Ptr<v8_isolate::Isolate>,
    pub context: Global<Context>,
    pub promise_resolver: Global<PromiseResolver>,
    pub module: Global<Value>,
}

rt::derives!(InstantiateBytesResultResolver, base: InstantiationResultResolver);

impl InstantiateBytesResultResolver {
    #[inline(always)]
    pub unsafe fn delete(&self) {
        ((*self.p().cast::<Ptr<InstantiateBytesResultResolverVtable>>()).delete)(self.p().raw())
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(INSTANTIATE_BYTES_RESULT_RESOLVER_VTABLE));
        self.module.destroy();
        self.promise_resolver.destroy();
        self.context.destroy();
        InstantiationResultResolver::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        isolate: Ptr<v8_isolate::Isolate>,
        context: Local<Context>,
        promise_resolver: Local<PromiseResolver>,
        module: Local<Value>,
    ) {
        *self.p().cast::<InstantiationResultResolver>().m() = InstantiationResultResolver::new();
        self.m().vptr = Ptr::new(rt::table!(INSTANTIATE_BYTES_RESULT_RESOLVER_VTABLE));
        self.m().isolate = isolate;
        self.m().context = Global::with_isolate(isolate, context);
        self.m().promise_resolver = Global::with_isolate(isolate, promise_resolver);
        self.m().module = Global::with_isolate(isolate, module);
        self.context.set_weak();
        self.promise_resolver
            .annotate_strong_retainer(INSTANTIATE_BYTES_RESULT_RESOLVER_GLOBAL_PROMISE_HANDLE.p().cast());
        self.module.annotate_strong_retainer(GLOBAL_MODULE_HANDLE.p().cast());
    }

    #[inline]
    pub unsafe fn on_instantiation_succeeded(&self, instance: DirectHandle<WasmInstanceObject>) {
        if self.context.is_empty() {
            return;
        }
        let i_isolate = self.isolate.cast::<Isolate>();
        // The result is a JSObject with 2 fields which contain the
        // WasmInstanceObject and the WasmModuleObject.
        let result = <DirectHandle<JSObject>>::from_handle(i_isolate.factory().new_js_object(
            DirectHandle::from_handle(i_isolate.object_function()),
            AllocationType::Young,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        JSObject::add_property_str(
            i_isolate,
            result,
            c"module".p(),
            Utils::open_direct_handle_data(self.module.get(self.isolate).deref().cast()),
            NONE,
        );
        JSObject::add_property_str(
            i_isolate,
            result,
            c"instance".p(),
            DirectHandle::from_direct_handle_wasm_instance_object(instance),
            NONE,
        );
        let callback = i_isolate.wasm_async_resolve_promise_callback();
        rt::check!(callback.is_some(), v8_fatal, c"callback");
        rt::known(callback)(
            self.isolate.raw(),
            rt::same_bytes(self.context.get(self.isolate)),
            rt::same_bytes(self.promise_resolver.get(self.isolate)),
            rt::same_bytes(Local::<Value>::from_local_object(Utils::to_local_js_object(result))),
            WasmAsyncSuccess::Success as i32,
        );
    }

    #[inline]
    pub unsafe fn on_instantiation_failed(&self, error_reason: DirectHandle<JSAny, Handle<JSAny>>) {
        if self.context.is_empty() {
            return;
        }
        let callback = self.isolate.cast::<Isolate>().wasm_async_resolve_promise_callback();
        rt::check!(callback.is_some(), v8_fatal, c"callback");
        rt::known(callback)(
            self.isolate.raw(),
            rt::same_bytes(self.context.get(self.isolate)),
            rt::same_bytes(self.promise_resolver.get(self.isolate)),
            rt::same_bytes(Utils::to_local_object(DirectHandle::from_direct_handle_js_any(error_reason))),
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
        type_info: ptr::null(),
        slots: InstantiateBytesResultResolverVtable {
            on_instantiation_succeeded: |p0, p1| unsafe { (*p0).on_instantiation_succeeded(rt::same_bytes(p1)) },
            on_instantiation_failed: |p0, p1| unsafe { (*p0).on_instantiation_failed(rt::same_bytes(p1)) },
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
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
    pub isolate: Ptr<v8_isolate::Isolate>,
    pub context: Global<Context>,
    pub promise_resolver: Global<PromiseResolver>,
    pub imports: Global<Value>,
}

rt::derives!(AsyncInstantiateCompileResultResolver, base: CompilationResultResolver);

impl AsyncInstantiateCompileResultResolver {
    #[inline(always)]
    pub unsafe fn dyn_destroy(&self) {
        ((*self.p().cast::<Ptr<AsyncInstantiateCompileResultResolverVtable>>()).destroy)(self.p().raw())
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(ASYNC_INSTANTIATE_COMPILE_RESULT_RESOLVER_VTABLE));
        self.imports.destroy();
        self.promise_resolver.destroy();
        self.context.destroy();
        CompilationResultResolver::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        isolate: Ptr<v8_isolate::Isolate>,
        context: Local<Context>,
        promise_resolver: Local<PromiseResolver>,
        imports: Local<Value>,
    ) {
        *self.p().cast::<CompilationResultResolver>().m() = CompilationResultResolver::new();
        self.m().vptr = Ptr::new(rt::table!(ASYNC_INSTANTIATE_COMPILE_RESULT_RESOLVER_VTABLE));
        self.m().finished = false;
        self.m().isolate = isolate;
        self.m().context = Global::with_isolate(isolate, context);
        self.m().promise_resolver = Global::with_isolate(isolate, promise_resolver);
        self.m().imports = Global::with_isolate(isolate, imports);
        self.context.set_weak();
        self.promise_resolver
            .annotate_strong_retainer(ASYNC_INSTANTIATE_COMPILE_RESULT_RESOLVER_GLOBAL_PROMISE_HANDLE.p().cast());
        self.imports.annotate_strong_retainer(GLOBAL_IMPORTS_HANDLE.p().cast());
    }

    #[inline]
    pub unsafe fn on_compilation_succeeded(&self, result: DirectHandle<WasmModuleObject>) {
        if self.finished {
            return;
        }
        self.m().finished = true;
        get_wasm_engine().async_instantiate(
            self.isolate.cast(),
            unique_ptr::<InstantiationResultResolver, default_delete<InstantiationResultResolver>>::from_unique_ptr(
                Ptr::to(
                    &mut rt::scoped({
                        let a = self.context.get(self.isolate);
                        let a_2 = self.promise_resolver.get(self.isolate);
                        make_unique_instantiate_bytes_result_resolver(
                            self.isolate,
                            a,
                            a_2,
                            Utils::to_local_object(cast::<Object, WasmModuleObject, _, _>(result)),
                        )
                    })
                    .0,
                ),
            ),
            result,
            imports_as_maybe_receiver(Utils::open_direct_handle_data(self.imports.get(self.isolate).deref().cast())),
        );
    }

    #[inline]
    pub unsafe fn on_compilation_failed(&self, error_reason: DirectHandle<JSAny, Handle<JSAny>>) {
        if self.finished {
            return;
        }
        self.m().finished = true;
        if self.context.is_empty() {
            return;
        }
        let callback = self.isolate.cast::<Isolate>().wasm_async_resolve_promise_callback();
        rt::check!(callback.is_some(), v8_fatal, c"callback");
        rt::known(callback)(
            self.isolate.raw(),
            rt::same_bytes(self.context.get(self.isolate)),
            rt::same_bytes(self.promise_resolver.get(self.isolate)),
            rt::same_bytes(Utils::to_local_object(DirectHandle::from_direct_handle_js_any(error_reason))),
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
    type_info: ptr::null(),
    slots: AsyncInstantiateCompileResultResolverVtable {
        on_compilation_succeeded: |p0, p1| unsafe { (*p0).on_compilation_succeeded(rt::same_bytes(p1)) },
        on_compilation_failed: |p0, p1| unsafe { (*p0).on_compilation_failed(rt::same_bytes(p1)) },
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

/// Web IDL: '[EnforceRange] unsigned long'
/// https://heycam.github.io/webidl/#EnforceRange
pub unsafe fn enforce_uint32(
    argument_name: Ptr<i8>,
    v: DirectHandle<Object, Handle<Object>>,
    isolate: Ptr<Isolate>,
    thrower: Ptr<ErrorThrower>,
) -> optional_2<u32> {
    let mut num = DirectHandle::<Number, Handle<Number>>::new();
    if !Object::to_number_object_direct_handle(isolate, v).to_handle_direct_handle_ptr(num.p()) {
        return optional_2::from_nullopt_t(NULLOPT);
    }
    let double_number = Object::number_value(num.deref());
    if !isfinite_f64(double_number) {
        thrower.type_error(c"%s must be convertible to a valid number".p(), rt::va!(argument_name));
        return optional_2::from_nullopt_t(NULLOPT);
    }
    if double_number < 0.0 {
        thrower.type_error(c"%s must be non-negative".p(), rt::va!(argument_name));
        return optional_2::from_nullopt_t(NULLOPT);
    }
    if double_number > u32::MAX as f64 {
        thrower.type_error(c"%s must be in the unsigned long range".p(), rt::va!(argument_name));
        return optional_2::from_nullopt_t(NULLOPT);
    }
    optional_2::from_value(rt::f64_to_u32(double_number))
}

/// First step of address_value_to_u64, for addrtype == "i64".
pub unsafe fn enforce_bigint_uint64(
    argument_name: Ptr<i8>,
    v: DirectHandle<Object, Handle<Object>>,
    isolate: Ptr<Isolate>,
    thrower: Ptr<ErrorThrower>,
) -> optional_2<usize> {
    let mut bigint = <DirectHandle<BigInt>>::new();
    if !BigInt::from_object_direct_handle(isolate, v).to_handle(bigint.p()) {
        return optional_2::from_nullopt_t(NULLOPT);
    }
    let mut lossless = false;
    let result = bigint.as_uint64(lossless.p());
    if !lossless {
        thrower.type_error(c"%s must be in u64 range".p(), rt::va!(argument_name));
        return optional_2::from_nullopt_t(NULLOPT);
    }
    optional_2::from_value(result)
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

pub unsafe fn record_compilation_method(isolate: Ptr<Isolate>, method: CompilationMethod) {
    isolate.counters().wasm_compilation_method().add_sample(method as i32);
}

/// A scope object with accessors and destructor DCHECKs to be used in
/// implementations of Wasm JS-API methods.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmJSApiScope {
    pub callback_info: Ptr<FunctionCallbackInfo<Value>>,
    pub isolate: Ptr<Isolate>,
    pub handle_scope: HandleScope,
    pub thrower: ErrorThrower,
}

impl WasmJSApiScope {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.thrower.destroy();
        self.handle_scope.destroy();
    }

    #[inline]
    pub unsafe fn construct(&self, callback_info: Ptr<FunctionCallbackInfo<Value>>, api_name: Ptr<i8>) {
        self.m().callback_info = callback_info;
        self.m().isolate = callback_info.get_isolate().cast();
        self.m().handle_scope = HandleScope::new(self.isolate);
        self.m().thrower = ErrorThrower::new(self.isolate, api_name);
        rt::dcheck!(validate_callback_info_value(callback_info));
    }

    #[inline]
    pub unsafe fn callback_info(&self) -> Ptr<FunctionCallbackInfo<Value>> { self.callback_info }

    #[inline]
    pub unsafe fn api_name(&self) -> Ptr<i8> { self.thrower.context_name() }

    #[inline]
    pub unsafe fn thrower(&self) -> Ptr<ErrorThrower> { self.thrower.p() }

    #[inline]
    pub unsafe fn isolate_and_thrower(&self) -> pair<Ptr<Isolate>, Ptr<ErrorThrower>> {
        pair::with_t1(self.isolate, self.thrower.p())
    }

    /// Accessor for all essential fields. To be decomposed into individual aliases
    /// via structured binding.
    #[inline]
    pub unsafe fn isolates_and_thrower(&self) -> tuple<Ptr<v8_isolate::Isolate>, Ptr<Isolate>, Ptr<ErrorThrower>> {
        tuple::with_3_values_0(self.v8_isolate(), self.isolate, self.thrower.p())
    }

    #[inline]
    pub unsafe fn v8_isolate(&self) -> Ptr<v8_isolate::Isolate> { self.isolate.cast() }
}

impl rt::Destroy for WasmJSApiScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmJSApiScope) { WasmJSApiScope::destroy(&*this) }
}

/// Equivalent to WasmJSApiScope for Wasm constructors, which are implemented as
/// CPP builtins rather than v8::FunctionCallbacks.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmJSConstructorScope {
    pub isolate: Ptr<Isolate>,
    pub handle_scope: HandleScope,
    pub thrower: ErrorThrower,
}

impl WasmJSConstructorScope {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.thrower.destroy();
        self.handle_scope.destroy();
    }

    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>, api_name: Ptr<i8>) -> Self {
        Self { isolate, handle_scope: HandleScope::new(isolate), thrower: ErrorThrower::new(isolate, api_name) }
    }

    #[inline]
    // DCHECK(isolate->has_exception() || thrower.error());
    pub unsafe fn assert_exception(&self) -> TaggedObject {
        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(self.isolate).exception().base.base.base)
    }

    #[inline]
    pub unsafe fn thrower(&self) -> Ptr<ErrorThrower> { self.thrower.p() }
}

impl rt::Destroy for WasmJSConstructorScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmJSConstructorScope) { WasmJSConstructorScope::destroy(&*this) }
}

/// Check that the constructor was invoked with `new`. This is separate from
/// get_derived_map below because argument validation (which can observably call
/// user JS) must happen before reading `new.target.prototype` in get_derived_map.
pub unsafe fn check_construct_call(args: BuiltinArguments, thrower: Ptr<ErrorThrower>, name: Ptr<i8>) -> bool {
    if is_undefined(args.new_target().deref_heap_object()) {
        thrower.type_error(c"%s must be invoked with 'new'".p(), rt::va!(name));
        return false;
    }
    true
}

/// Compute the initial or derived map from `target` and `new.target`.
/// Requires check_construct_call to have succeeded first.
pub unsafe fn get_derived_map(isolate: Ptr<Isolate>, args: BuiltinArguments) -> MaybeDirectHandle<Map> {
    MaybeDirectHandle::from_maybe_handle(JSFunction::get_derived_map(
        isolate,
        DirectHandle::from_handle(args.target()),
        DirectHandle::from_handle(cast::<JSReceiver, HeapObject, _, Handle_2<JSReceiver>>(args.new_target())),
    ))
}

#[cfg(not(feature = "libv8.so"))]
/// Adapter to invoke the embedder-supplied Wasm module/instance callback (or
/// the deprecated v8::ExtensionCallback, which expects a
/// v8::FunctionCallbackInfo) from a CPP constructor builtin.
/// Returns true if the callback handled the call (by throwing an exception) and
/// the caller should abort, or false if normal execution should proceed.
/// TODO(crbug.com/572830550): Remove deprecated_callback once embedders have
/// migrated to WasmModuleCallback / WasmInstanceCallback.
pub unsafe fn invoke_wasm_embedder_callback(
    isolate: Ptr<Isolate>,
    callback: Option<unsafe fn(*mut v8_isolate::Isolate, usize) -> bool>,
    deprecated_callback: Option<unsafe fn(*const FunctionCallbackInfo<Value>) -> bool>,
    args: BuiltinArguments,
) -> bool {
    let arg0 = DirectHandle::<Object, Handle<Object>>::from_handle(args.at_or_undefined(isolate, 1));
    if callback.is_some()
        && rt::known(callback)(isolate.raw() as *mut v8_isolate::Isolate, rt::same_bytes(Utils::to_local_object(arg0)))
    {
        return true;
    }
    if deprecated_callback.is_none() {
        return false;
    }
    // Synthesize a minimal FunctionCallbackInfo with argc, isolate, and arg0.
    let mut values: [usize; (FunctionCallbackArguments::FIRST_JS_ARGUMENT_INDEX + 1) as usize] =
        [0; (FunctionCallbackArguments::FIRST_JS_ARGUMENT_INDEX + 1) as usize];
    values[FunctionCallbackArguments::ARGC_INDEX as usize] = 1;
    values[FunctionCallbackArguments::ISOLATE_INDEX as usize] = isolate.raw() as usize;
    values[FunctionCallbackArguments::FIRST_JS_ARGUMENT_INDEX as usize] = arg0.deref_object().ptr();
    rt::known(deprecated_callback)(values.p().raw() as *const FunctionCallbackInfo<Value>)
}

/// WebAssembly.compile(bytes, options) -> Promise
pub unsafe fn web_assembly_compile_impl(info: Ptr<FunctionCallbackInfo<Value>>) {
    rt::object!(js_api_scope = WasmJSApiScope::construct(info, c"WebAssembly.compile()".p()));
    let (isolate, i_isolate, thrower) = js_api_scope.isolates_and_thrower().parts();
    record_compilation_method(i_isolate, CompilationMethod::AsyncCompilation);
    let context = isolate.get_current_context();
    let mut promise_resolver = Local::<PromiseResolver>::new();
    if !PromiseResolver::make(context).to_local(promise_resolver.p()) {
        return;
    }
    let promise = promise_resolver.get_promise();
    Ptr::to(&mut info.get_return_value()).set_local(promise);
    let p = rt::operator_new(size_of::<AsyncCompilationResolver>()).cast::<AsyncCompilationResolver>();
    p.construct(isolate, context, promise_resolver);
    rt::scoped!(
        shared_ptr<CompilationResultResolver>,
        resolver = <shared_ptr<CompilationResultResolver>>::with_ptr_2(p)
    );
    let native_context = <DirectHandle<NativeContext>>::from_handle(i_isolate.native_context());
    if !is_wasm_codegen_allowed(i_isolate, native_context) {
        let error =
            error_string_for_codegen(i_isolate, DirectHandle::from_direct_handle_native_context(native_context));
        thrower.compile_error(c"%s".p(), rt::va!(rt::scoped(error.to_c_string(Ptr::null())).0.get()));
        resolver.on_compilation_failed(DirectHandle::from_direct_handle_js_object(thrower.reify()));
        return;
    }
    rt::object!(UniqueArray<u8>, bytes = get_and_copy_first_argument_as_bytes(info, max_module_size(), thrower));
    if bytes.empty() {
        resolver.on_compilation_failed(DirectHandle::from_direct_handle_js_object(thrower.reify()));
        return;
    }
    let enabled_features = WasmEnabledFeatures::from_isolate(i_isolate);
    rt::object!(
        CompileTimeImports,
        compile_imports = WasmJs::compile_time_imports_from_argument(
            Utils::open_direct_handle_data(info.index(1).deref().cast()),
            i_isolate,
            enabled_features
        )
    );
    if i_isolate.has_exception() {
        if i_isolate.is_execution_terminating() {
            return;
        }
        let exception = DirectHandle::<JSAny, Handle<JSAny>>::with_object(
            cast::<JSAny, Object, _, TaggedUnion<JSAny, TaggedObject>>(i_isolate.exception()),
            i_isolate,
        );
        i_isolate.clear_exception();
        resolver.on_compilation_failed(exception);
        return;
    }
    rt::temp!(t_2, CompileTimeImports);
    rt::temp!(t_3, UniqueArray<u8>);
    get_wasm_engine().async_compile(
        i_isolate,
        enabled_features,
        {
            t_2.p().construct_move(compile_imports);
            t_2.live()
        },
        shared_ptr::new_move(resolver.p()),
        {
            t_3.p().construct(bytes);
            t_3.live()
        },
        js_api_scope.api_name(),
    );
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn wasm_streaming_callback_for_testing(info: Ptr<FunctionCallbackInfo<Value>>) {
    rt::object!(js_api_scope = WasmJSApiScope::construct(info, c"WebAssembly.compile()".p()));
    let thrower = js_api_scope.thrower();
    rt::scoped!(shared_ptr<WasmStreaming>, streaming = WasmStreaming::unpack(info.get_isolate(), info.data_v2()));
    // We don't check the buffer length up front, to allow d8 to test that the
    // streaming decoder implementation handles overly large inputs correctly.
    let unlimited: usize = usize::MAX;
    rt::object!(UniqueArray<u8>, bytes = get_and_copy_first_argument_as_bytes(info, unlimited, thrower));
    if bytes.empty() {
        streaming.abort(MaybeLocal::from_local_2(Utils::to_local_js_object(thrower.reify())));
        return;
    }
    streaming.on_bytes_received(bytes.begin(), bytes.size());
    streaming
        .finish(Ptr::to(&mut rt::scoped(function::<*const __policy_storage, *mut ModuleCachingInterface>::new()).0));
    check!(!thrower.error(), c"!thrower.error()");
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn wasm_streaming_callback_for_testing_plain(p0: *const FunctionCallbackInfo<Value>) {
    wasm_streaming_callback_for_testing(Ptr::new(p0))
}

pub unsafe fn wasm_streaming_start_callback(info: Ptr<FunctionCallbackInfo<Value>>) {
    rt::dcheck!(validate_callback_info_value(info));
    let isolate = info.get_isolate().cast::<Isolate>();
    let managed = cast::<CppGCManaged<WasmStreaming>, Object, _, DirectHandle<CppGCManaged<WasmStreaming>>>(
        Utils::open_direct_handle_data(info.data_v2().deref()),
    );
    if !rt::scoped(managed.get::<{ TypeIdForManaged::<WasmStreaming>::VALUE as u32 }>()).0.to_bool() {
        return;
    }
    rt::known(isolate.wasm_streaming_callback())(info.raw());
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn wasm_streaming_start_callback_plain(p0: *const FunctionCallbackInfo<Value>) {
    wasm_streaming_start_callback(Ptr::new(p0))
}

pub unsafe fn wasm_streaming_promise_failed_callback(info: Ptr<FunctionCallbackInfo<Value>>) {
    rt::dcheck!(validate_callback_info_value(info));
    rt::scoped!(shared_ptr<WasmStreaming>, streaming = WasmStreaming::unpack(info.get_isolate(), info.data_v2()));
    if !streaming.to_bool() {
        return;
    }
    streaming.abort(MaybeLocal::from_local(info.index(0)));
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn wasm_streaming_promise_failed_callback_plain(p0: *const FunctionCallbackInfo<Value>) {
    wasm_streaming_promise_failed_callback(Ptr::new(p0))
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn start_async_compilation_with_resolver(
    js_api_scope: Ptr<WasmJSApiScope>,
    response_or_promise: Local<Value>,
    options_arg: DirectHandle<Object, Handle<Object>>,
    mut resolver: shared_ptr<CompilationResultResolver>,
) {
    let _resolver = rt::guard(resolver.p());
    let (isolate, i_isolate, thrower) = js_api_scope.isolates_and_thrower().parts();
    let context = isolate.get_current_context();
    let native_context = <DirectHandle<NativeContext>>::from_handle(i_isolate.native_context());
    if !is_wasm_codegen_allowed(i_isolate, native_context) {
        let error =
            error_string_for_codegen(i_isolate, DirectHandle::from_direct_handle_native_context(native_context));
        thrower.compile_error(c"%s".p(), rt::va!(rt::scoped(error.to_c_string(Ptr::null())).0.get()));
        resolver.on_compilation_failed(DirectHandle::from_direct_handle_js_object(thrower.reify()));
        return;
    }
    let enabled_features = WasmEnabledFeatures::from_isolate(i_isolate);
    rt::object!(
        CompileTimeImports,
        compile_imports = WasmJs::compile_time_imports_from_argument(options_arg, i_isolate, enabled_features)
    );
    if i_isolate.has_exception() {
        if i_isolate.is_execution_terminating() {
            return;
        }
        let exception = DirectHandle::<JSAny, Handle<JSAny>>::with_object(
            cast::<JSAny, Object, _, TaggedUnion<JSAny, TaggedObject>>(i_isolate.exception()),
            i_isolate,
        );
        i_isolate.clear_exception();
        resolver.on_compilation_failed(exception);
        return;
    }
    // Allocate the streaming decoder in a CppGCManaged so we can pass it to the
    // embedder.
    rt::scoped!(
        shared_ptr<WasmStreaming>,
        streaming = make_shared_with_arg::<
            WasmStreaming,
            _,
            Ptr<unique_ptr<WasmStreamingImpl, default_delete<WasmStreamingImpl>>>,
        >(Ptr::to(
            &mut rt::scoped(make_unique_with_args_wasm_streaming_impl_str(
                i_isolate,
                js_api_scope.api_name(),
                compile_imports,
                resolver.p()
            ))
            .0
        ))
    );
    let data = <DirectHandle<CppGCManaged<WasmStreaming>>>::from_handle(CppGCManaged::<WasmStreaming>::create(
        i_isolate,
        0,
        shared_ptr::new_copy(streaming),
        AllocationType::Young,
    ));
    let callback_data = Utils::convert_object::<Data>(cast::<Object, CppGCManaged<WasmStreaming>, _, _>(data));
    rt::dcheck!(i_isolate.wasm_streaming_callback().is_some());
    let mut compile_callback = Local::<Function>::new();
    let mut reject_callback = Local::<Function>::new();
    if !Function::make(
        context,
        Some(wasm_streaming_start_callback_plain),
        callback_data,
        1,
        ConstructorBehavior::Allow,
        SideEffectType::HasSideEffect,
    )
    .to_local(compile_callback.p())
        || !Function::make(
            context,
            Some(wasm_streaming_promise_failed_callback_plain),
            callback_data,
            1,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
        )
        .to_local(reject_callback.p())
    {
        return;
    }
    // The parameter may be of type {Response} or of type {Promise<Response>}.
    // Treat either case of parameter as Promise.resolve(parameter)
    // as per https://www.w3.org/2001/tag/doc/promises-guide#resolve-arguments

    // Ending with:
    //    return Promise.resolve(parameter).then(compile_callback);
    let mut input_resolver = Local::<PromiseResolver>::new();
    if !PromiseResolver::make(context).to_local(input_resolver.p())
        || input_resolver.resolve(context, response_or_promise).is_nothing()
    {
        return;
    }
    // Calling `then` on the promise can fail if the user monkey-patched stuff,
    // see https://crbug.com/374820218 / https://crbug.com/396461004.
    // If this does not fail, then the {compile_callback} will start streaming
    // compilation, which will eventually resolve the promise we set as result
    // value.
    if input_resolver.get_promise().then_with_on_rejected(context, compile_callback, reject_callback).is_empty() {
        streaming.abort(MaybeLocal::new());
    }
}

/// WebAssembly.compileStreaming(Response | Promise<Response>, options)
///   -> Promise<WebAssembly.Module>
pub unsafe fn web_assembly_compile_streaming(info: Ptr<FunctionCallbackInfo<Value>>) {
    rt::object!(js_api_scope = WasmJSApiScope::construct(info, c"WebAssembly.compileStreaming()".p()));
    let (isolate, i_isolate, _) = js_api_scope.isolates_and_thrower().parts();
    record_compilation_method(i_isolate, CompilationMethod::StreamingCompilation);
    let context = isolate.get_current_context();
    // Create and assign the return value of this function.
    let mut promise_resolver = Local::<PromiseResolver>::new();
    if !PromiseResolver::make(context).to_local(promise_resolver.p()) {
        return;
    }
    let promise = promise_resolver.get_promise();
    Ptr::to(&mut info.get_return_value()).set_local(promise);
    // Prepare the CompilationResultResolver for the compilation.
    rt::scoped!(
        shared_ptr<AsyncCompilationResolver>,
        resolver =
            make_shared_with_3_args::<AsyncCompilationResolver, _, _, _, _, _>(isolate, context, promise_resolver)
    );
    start_async_compilation_with_resolver(
        js_api_scope,
        info.index(0),
        Utils::open_direct_handle_data(info.index(1).deref().cast()),
        shared_ptr::from_shared_ptr_copy(resolver),
    );
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn web_assembly_compile_streaming_plain(p0: *const FunctionCallbackInfo<Value>) {
    web_assembly_compile_streaming(Ptr::new(p0))
}

/// WebAssembly.validate(bytes, options) -> bool
pub unsafe fn web_assembly_validate_impl(info: Ptr<FunctionCallbackInfo<Value>>) {
    rt::object!(js_api_scope = WasmJSApiScope::construct(info, c"WebAssembly.validate()".p()));
    let pair { first: isolate, second: thrower } = js_api_scope.isolate_and_thrower();
    let return_value = info.get_return_value();
    // Always copy. Even if the buffer isn't shared,
    // {WasmJs::compile_time_imports_from_argument} could detach it.
    rt::object!(UniqueArray<u8>, bytes = get_and_copy_first_argument_as_bytes(info, max_module_size(), thrower));
    if bytes.empty() {
        // Propagate anything except wasm exceptions.
        if !thrower.wasm_error() {
            return;
        }
        // Clear wasm exceptions; return false instead.
        thrower.reset();
        return_value.set_bool(false);
        return;
    }
    let enabled_features = WasmEnabledFeatures::from_isolate(isolate);
    rt::object!(
        CompileTimeImports,
        compile_imports = WasmJs::compile_time_imports_from_argument(
            Utils::open_direct_handle_data(info.index(1).deref().cast()),
            isolate,
            enabled_features
        )
    );
    if isolate.has_exception() {
        if isolate.is_execution_terminating() {
            return;
        }
        isolate.clear_exception();
        return_value.set_bool(false);
        return;
    }
    let validated: bool = {
        rt::temp!(t_2, CompileTimeImports);
        get_wasm_engine().sync_validate(
            isolate,
            enabled_features,
            {
                t_2.p().construct_move(compile_imports);
                t_2.live()
            },
            Vector::from_span(bytes.as_span()),
        )
    };
    return_value.set_bool(validated);
}

/// new WebAssembly.Module(bytes, options) -> WebAssembly.Module
pub unsafe fn builtin_impl_web_assembly_module(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    rt::scoped!(
        WasmJSConstructorScope,
        js_api_scope = WasmJSConstructorScope::new(isolate, c"WebAssembly.Module()".p())
    );
    let thrower = js_api_scope.thrower();
    if invoke_wasm_embedder_callback(
        isolate,
        isolate.wasm_module_callback(),
        isolate.deprecated_wasm_module_callback(),
        args,
    ) {
        return js_api_scope.assert_exception();
    }
    record_compilation_method(isolate, CompilationMethod::SyncCompilation);
    if !check_construct_call(args, thrower, c"WebAssembly.Module".p()) {
        return js_api_scope.assert_exception();
    }
    let native_context = <DirectHandle<NativeContext>>::from_handle(isolate.native_context());
    if !is_wasm_codegen_allowed(isolate, native_context) {
        let error = error_string_for_codegen(isolate, DirectHandle::from_direct_handle_native_context(native_context));
        thrower.compile_error(c"%s".p(), rt::va!(rt::scoped(error.to_c_string(Ptr::null())).0.get()));
        return js_api_scope.assert_exception();
    }
    rt::object!(
        UniqueArray<u8>,
        bytes = get_and_copy_argument_as_bytes(
            DirectHandle::<Object, Handle<Object>>::from_handle(args.at_or_undefined(isolate, 1)),
            max_module_size(),
            thrower
        )
    );
    if bytes.empty() {
        return js_api_scope.assert_exception();
    }
    let enabled_features = WasmEnabledFeatures::from_isolate(isolate);
    rt::object!(
        CompileTimeImports,
        compile_imports = WasmJs::compile_time_imports_from_argument(
            DirectHandle::<Object, Handle<Object>>::from_handle(args.at_or_undefined(isolate, 2)),
            isolate,
            enabled_features
        )
    );
    if isolate.has_exception() {
        // TODO(14179): Does this need different error message handling?
        return js_api_scope.assert_exception();
    }
    let mut map = <DirectHandle<Map>>::new();
    if !get_derived_map(isolate, args).to_handle(map.p()) {
        return js_api_scope.assert_exception();
    }
    let mut module_obj = <DirectHandle<WasmModuleObject>>::new();
    if {
        rt::temp!(t, CompileTimeImports);
        rt::temp!(t_2, UniqueArray<u8>);
        !get_wasm_engine()
            .sync_compile(
                isolate,
                enabled_features,
                {
                    t.p().construct_move(compile_imports);
                    t.live()
                },
                thrower,
                {
                    t_2.p().construct(bytes);
                    t_2.live()
                },
                string_view::new(),
                MaybeDirectHandle::from_direct_handle(map),
            )
            .to_handle(module_obj.p())
    } {
        return js_api_scope.assert_exception();
    }
    TaggedObject::from_tagged_impl(module_obj.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn WebAssemblyModule(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // new WebAssembly.Module(bytes, options) -> WebAssembly.Module
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_web_assembly_module(args, isolate).ptr()
    }
}

/// WebAssembly.Module.imports(module) -> Array<Import>
pub unsafe fn web_assembly_module_imports_impl(info: Ptr<FunctionCallbackInfo<Value>>) {
    rt::object!(js_api_scope = WasmJSApiScope::construct(info, c"WebAssembly.Module.imports()".p()));
    let pair { first: isolate, second: thrower } = js_api_scope.isolate_and_thrower();
    let mut module_object = <DirectHandle<WasmModuleObject>>::new();
    if !get_first_argument_as_module(info, thrower).to_handle(module_object.p()) {
        return;
    }
    let imports = get_imports(isolate, module_object);
    Ptr::to(&mut info.get_return_value()).set_local(Utils::to_local_js_array(imports));
}

/// WebAssembly.Module.exports(module) -> Array<Export>
pub unsafe fn web_assembly_module_exports_impl(info: Ptr<FunctionCallbackInfo<Value>>) {
    rt::object!(js_api_scope = WasmJSApiScope::construct(info, c"WebAssembly.Module.exports()".p()));
    let pair { first: isolate, second: thrower } = js_api_scope.isolate_and_thrower();
    let mut module_object = <DirectHandle<WasmModuleObject>>::new();
    if !get_first_argument_as_module(info, thrower).to_handle(module_object.p()) {
        return;
    }
    let exports = get_exports(isolate, module_object);
    Ptr::to(&mut info.get_return_value()).set_local(Utils::to_local_js_array(exports));
}

/// WebAssembly.Module.customSections(module, name) -> Array<Section>
pub unsafe fn web_assembly_module_custom_sections_impl(info: Ptr<FunctionCallbackInfo<Value>>) {
    rt::object!(js_api_scope = WasmJSApiScope::construct(info, c"WebAssembly.Module.customSections()".p()));
    let pair { first: isolate, second: thrower } = js_api_scope.isolate_and_thrower();
    let mut module_object = <DirectHandle<WasmModuleObject>>::new();
    if !get_first_argument_as_module(info, thrower).to_handle(module_object.p()) {
        return;
    }
    let custom_section_name = Utils::open_direct_handle_data(info.index(1).deref().cast());
    if is_undefined_object(custom_section_name.deref_object()) {
        thrower.type_error(c"Argument 1 is required".p(), rt::va!());
        return;
    }
    let mut name = <DirectHandle<String>>::new();
    if !Object::to_string_object_direct_handle(isolate, custom_section_name).to_handle(name.p()) {
        return;
    }
    let custom_sections = get_custom_sections(isolate, module_object, name, thrower);
    if thrower.error() {
        return;
    }
    Ptr::to(&mut info.get_return_value()).set_local(Utils::to_local_js_array(custom_sections));
}

/// new WebAssembly.Instance(module, imports) -> WebAssembly.Instance
pub unsafe fn builtin_impl_web_assembly_instance(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    rt::scoped!(
        WasmJSConstructorScope,
        js_api_scope = WasmJSConstructorScope::new(isolate, c"WebAssembly.Instance()".p())
    );
    let thrower = js_api_scope.thrower();
    record_compilation_method(isolate, CompilationMethod::AsyncInstantiation);
    isolate.count_usage(UseCounterFeature::WebAssemblyInstantiation);
    if invoke_wasm_embedder_callback(
        isolate,
        isolate.wasm_instance_callback(),
        isolate.deprecated_wasm_instance_callback(),
        args,
    ) {
        return js_api_scope.assert_exception();
    }
    if !check_construct_call(args, thrower, c"WebAssembly.Instance".p()) {
        return js_api_scope.assert_exception();
    }
    let mut module_object = <DirectHandle<WasmModuleObject>>::new();
    if !get_argument_as_module(DirectHandle::from_handle(args.at_or_undefined(isolate, 1)), thrower)
        .to_handle(module_object.p())
    {
        return js_api_scope.assert_exception();
    }
    let ffi = DirectHandle::<Object, Handle<Object>>::from_handle(args.at_or_undefined(isolate, 2));
    if !is_undefined_object(ffi.deref_object()) && !is_js_receiver(ffi.deref_object()) {
        thrower.type_error(c"Argument 1 must be an object".p(), rt::va!());
        return js_api_scope.assert_exception();
    }
    let mut map = <DirectHandle<Map>>::new();
    if !get_derived_map(isolate, args).to_handle(map.p()) {
        return js_api_scope.assert_exception();
    }
    let mut instance_obj = <DirectHandle<WasmInstanceObject>>::new();
    if !get_wasm_engine()
        .sync_instantiate(
            isolate,
            thrower,
            module_object,
            imports_as_maybe_receiver(ffi),
            MaybeDirectHandle::from_direct_handle(map),
        )
        .to_handle(instance_obj.p())
    {
        return js_api_scope.assert_exception();
    }
    TaggedObject::from_tagged_impl(instance_obj.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn WebAssemblyInstance(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // new WebAssembly.Instance(module, imports) -> WebAssembly.Instance
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_web_assembly_instance(args, isolate).ptr()
    }
}

/// WebAssembly.instantiateStreaming(
///     Response | Promise<Response> [, imports [, options]])
///   -> Promise<ResultObject>
/// (where ResultObject has a "module" and an "instance" field)
pub unsafe fn web_assembly_instantiate_streaming(info: Ptr<FunctionCallbackInfo<Value>>) {
    rt::object!(js_api_scope = WasmJSApiScope::construct(info, c"WebAssembly.instantiateStreaming()".p()));
    let (isolate, i_isolate, thrower) = js_api_scope.isolates_and_thrower().parts();
    record_compilation_method(i_isolate, CompilationMethod::StreamingInstantiation);
    i_isolate.count_usage(UseCounterFeature::WebAssemblyInstantiation);
    let context = isolate.get_current_context();
    // Create and assign the return value of this function.
    let mut result_resolver = Local::<PromiseResolver>::new();
    if !PromiseResolver::make(context).to_local(result_resolver.p()) {
        return;
    }
    let promise = result_resolver.get_promise();
    Ptr::to(&mut info.get_return_value()).set_local(promise);
    // If info.Length < 2, this will be undefined - see FunctionCallbackInfo.
    let ffi = Utils::open_direct_handle_data(info.index(1).deref().cast());
    if !is_undefined_object(ffi.deref_object()) && !is_js_receiver(ffi.deref_object()) {
        thrower.type_error(c"Argument 1 must be an object".p(), rt::va!());
        InstantiateModuleResultResolver::fail_instantiation(
            isolate,
            context,
            result_resolver,
            Local::from_local_object(Utils::to_local_js_object(thrower.reify())),
        );
        return;
    }
    rt::scoped!(
        shared_ptr<AsyncInstantiateCompileResultResolver>,
        compilation_resolver = make_shared_with_4_args::<AsyncInstantiateCompileResultResolver, _, _, _, _, _, _, _, _>(
            isolate,
            context,
            result_resolver,
            info.index(1)
        )
    );
    start_async_compilation_with_resolver(
        js_api_scope,
        info.index(0),
        Utils::open_direct_handle_data(info.index(2).deref().cast()),
        shared_ptr::from_shared_ptr(compilation_resolver.p()),
    );
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn web_assembly_instantiate_streaming_plain(p0: *const FunctionCallbackInfo<Value>) {
    web_assembly_instantiate_streaming(Ptr::new(p0))
}

pub unsafe fn make_internal_fixed_array(
    isolate: Ptr<Isolate>,
    args: Local<Context>,
    args_2: Local<PromiseResolver>,
    args_3: Local<Value>,
) -> Local<FixedArray> {
    let fixed_array = <DirectHandle<fixed_array::FixedArray>>::from_handle(isolate.factory().new_fixed_array(
        3,
        AllocationType::Young,
        AllocationHint::new(),
    ));
    let mut index: u32 = 0;
    let index = index.p();
    let add = move |obj: Local<Data>| {
        fixed_array.set_value(
            {
                let v = *index;
                *index.m() = v.wrapping_add(1);
                v
            },
            Utils::open_direct_handle_data(obj.deref()).deref_object(),
            DEFAULT_MODE,
        );
    };
    add(Local::<Data>::from_local_context(args));
    add(Local::<Data>::from_local_promise_resolver(args_2));
    add(Local::<Data>::from_local_value(args_3));
    // DCHECK_EQ(fixed_array->ulength().value(), index);
    Utils::fixed_array_to_local_direct_handle(fixed_array)
}

/// WebAssembly.instantiate(module, imports) -> WebAssembly.Instance
/// WebAssembly.instantiate(bytes, imports, options) ->
///     {module: WebAssembly.Module, instance: WebAssembly.Instance}
pub unsafe fn web_assembly_instantiate_impl(info: Ptr<FunctionCallbackInfo<Value>>) {
    rt::object!(js_api_scope = WasmJSApiScope::construct(info, c"WebAssembly.instantiate()".p()));
    let (isolate, i_isolate, thrower) = js_api_scope.isolates_and_thrower().parts();
    i_isolate.count_usage(UseCounterFeature::WebAssemblyInstantiation);
    let context = isolate.get_current_context();
    let mut instantiation_promise_resolver = Local::<PromiseResolver>::new();
    if !PromiseResolver::make(context).to_local(instantiation_promise_resolver.p()) {
        return;
    }
    let instantiation_promise = instantiation_promise_resolver.get_promise();
    Ptr::to(&mut info.get_return_value()).set_local(instantiation_promise);
    let first_arg = Utils::open_direct_handle_data(info.index(0).deref().cast());
    if !is_js_object(first_arg.deref_object()) {
        thrower.type_error(c"Argument 0 must be a buffer source or a WebAssembly.Module object".p(), rt::va!());
        InstantiateModuleResultResolver::fail_instantiation(
            isolate,
            context,
            instantiation_promise_resolver,
            Local::from_local_object(Utils::to_local_js_object(thrower.reify())),
        );
        return;
    }
    // If info.Length < 2, this will be undefined - see FunctionCallbackInfo.
    let ffi = Utils::open_direct_handle_data(info.index(1).deref().cast());
    if !is_undefined_object(ffi.deref_object()) && !is_js_receiver(ffi.deref_object()) {
        thrower.type_error(c"Argument 1 must be an object".p(), rt::va!());
        InstantiateModuleResultResolver::fail_instantiation(
            isolate,
            context,
            instantiation_promise_resolver,
            Local::from_local_object(Utils::to_local_js_object(thrower.reify())),
        );
        return;
    }
    if is_wasm_module_object(first_arg.deref_object()) {
        let module_obj = cast::<WasmModuleObject, Object, _, DirectHandle<WasmModuleObject>>(first_arg);
        let p =
            rt::operator_new(size_of::<InstantiateModuleResultResolver>()).cast::<InstantiateModuleResultResolver>();
        p.construct(isolate, context, instantiation_promise_resolver);
        rt::scoped!(unique_ptr<InstantiationResultResolver, default_delete<InstantiationResultResolver>>, resolver = unique_ptr::<InstantiationResultResolver, default_delete<InstantiationResultResolver>>::with_ptr(p.cast()));
        get_wasm_engine().async_instantiate(
            i_isolate,
            unique_ptr::new_move(resolver.p()),
            module_obj,
            imports_as_maybe_receiver(ffi),
        );
        return;
    }
    rt::object!(UniqueArray<u8>, bytes = get_and_copy_first_argument_as_bytes(info, max_module_size(), thrower));
    if bytes.empty() {
        InstantiateModuleResultResolver::fail_instantiation(
            isolate,
            context,
            instantiation_promise_resolver,
            Local::from_local_object(Utils::to_local_js_object(thrower.reify())),
        );
        return;
    }
    // The first parameter is a buffer source. We start a compilation, and then
    // chain the instantiation to that.
    let mut compilation_promise_resolver = Local::<PromiseResolver>::new();
    if !PromiseResolver::make(context).to_local(compilation_promise_resolver.p()) {
        return;
    }
    let compilation_promise = compilation_promise_resolver.get_promise();
    let instantiate_then_callback = WebAssemblyInstantiateImplClosure { _empty: 0 };
    let then_data = make_internal_fixed_array(i_isolate, context, instantiation_promise_resolver, info.index(1));
    let mut then_callback = Local::<Function>::new();
    if !Function::make(
        context,
        instantiate_then_callback.to_fn(),
        Local::<Data>::from_local_fixed_array(then_data),
        1,
        ConstructorBehavior::Allow,
        SideEffectType::HasSideEffect,
    )
    .to_local(then_callback.p())
    {
        return;
    }
    let reject_instantiation = WebAssemblyInstantiateImplClosure_2 { _empty: 0 };
    let mut reject_callback = Local::<Function>::new();
    if !Function::make(
        context,
        reject_instantiation.to_fn(),
        Local::from_local_promise_resolver(instantiation_promise_resolver),
        1,
        ConstructorBehavior::Allow,
        SideEffectType::HasSideEffect,
    )
    .to_local(reject_callback.p())
    {
        return;
    }
    if compilation_promise.then_with_on_rejected(context, then_callback, reject_callback).is_empty() {
        return;
    }
    let p = rt::operator_new(size_of::<AsyncCompilationResolver>()).cast::<AsyncCompilationResolver>();
    p.construct(isolate, context, compilation_promise_resolver);
    rt::scoped!(
        shared_ptr<CompilationResultResolver>,
        compilation_resolver = <shared_ptr<CompilationResultResolver>>::with_ptr_2(p)
    );
    // The first parameter is a buffer source, we have to check if we are allowed
    // to compile it.
    let native_context = <DirectHandle<NativeContext>>::from_handle(i_isolate.native_context());
    if !is_wasm_codegen_allowed(i_isolate, native_context) {
        let error =
            error_string_for_codegen(i_isolate, DirectHandle::from_direct_handle_native_context(native_context));
        thrower.compile_error(c"%s".p(), rt::va!(rt::scoped(error.to_c_string(Ptr::null())).0.get()));
        compilation_resolver.on_compilation_failed(DirectHandle::from_direct_handle_js_object(thrower.reify()));
        return;
    }
    let enabled_features = WasmEnabledFeatures::from_isolate(i_isolate);
    rt::object!(
        CompileTimeImports,
        compile_imports = WasmJs::compile_time_imports_from_argument(
            Utils::open_direct_handle_data(info.index(2).deref().cast()),
            i_isolate,
            enabled_features
        )
    );
    if i_isolate.has_exception() {
        if i_isolate.is_execution_terminating() {
            return;
        }
        let exception = DirectHandle::<JSAny, Handle<JSAny>>::with_object(
            cast::<JSAny, Object, _, TaggedUnion<JSAny, TaggedObject>>(i_isolate.exception()),
            i_isolate,
        );
        i_isolate.clear_exception();
        compilation_resolver.on_compilation_failed(exception);
        return;
    }
    rt::temp!(t_2, CompileTimeImports);
    rt::temp!(t_3, UniqueArray<u8>);
    get_wasm_engine().async_compile(
        i_isolate,
        enabled_features,
        {
            t_2.p().construct_move(compile_imports);
            t_2.live()
        },
        shared_ptr::new_move(compilation_resolver.p()),
        {
            t_3.p().construct(bytes);
            t_3.live()
        },
        js_api_scope.api_name(),
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WebAssemblyInstantiateImplClosure {
    pub _empty: u8,
}

impl WebAssemblyInstantiateImplClosure {
    #[inline]
    pub unsafe fn __invoke(info: Ptr<FunctionCallbackInfo<Value>>) { rt::zeroed!(Self).call(info); }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn __invoke_plain(p0: *const FunctionCallbackInfo<Value>) { Self::__invoke(Ptr::new(p0)) }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn to_fn(&self) -> Option<unsafe fn(*const FunctionCallbackInfo<Value>)> { Some(Self::__invoke_plain) }

    #[inline]
    pub unsafe fn call(&self, info: Ptr<FunctionCallbackInfo<Value>>) {
        let isolate2 = info.get_isolate();
        let i_isolate2 = isolate2.cast::<Isolate>();
        let _scope = rt::scoped(HandleScope::new(i_isolate2));
        let data = info.data_v2().as_fixed_array();
        // DCHECK_EQ(3, data->Length());
        let context = data.get(0).as_context();
        let promise_resolver = data.get(1).as_value().as_promise_resolver();
        let imports = data.get(2).as_value();
        let mut module_obj = <DirectHandle<WasmModuleObject>>::new();
        if !try_cast_direct_handle::<
            _,
            _,
            _,
            _,
            TaggedObject,
            CastTraitsImpl<WasmModuleObject>,
            CastTraitsWasmModuleObject,
            CastTraitsWasmModuleObject,
            (),
            _,
            _,
        >(Utils::open_direct_handle_data(info.index(0).deref().cast()), module_obj.p())
        {
            let callback = i_isolate2.wasm_async_resolve_promise_callback();
            rt::check!(callback.is_some(), v8_fatal, c"callback");
            let error = <DirectHandle<JSObject>>::from_handle(i_isolate2.factory().new_error_js_function_string(
                DirectHandle::from_handle(i_isolate2.type_error_function()),
                v8_str(
                    i_isolate2,
                    c"Illegal call to WebAssembly.instantiate callback: Argument is not a WasmModuleObject".p(),
                ),
                DirectHandle::new(),
            ));
            rt::known(callback)(
                isolate2.raw(),
                rt::same_bytes(context),
                rt::same_bytes(promise_resolver),
                rt::same_bytes(Local::<Value>::from_local_object(Utils::to_local_js_object(error))),
                WasmAsyncSuccess::Fail as i32,
            );
            return;
        }
        get_wasm_engine().async_instantiate(
            i_isolate2,
            unique_ptr::<InstantiationResultResolver, default_delete<InstantiationResultResolver>>::from_unique_ptr(
                Ptr::to(
                    &mut rt::scoped(make_unique_instantiate_bytes_result_resolver(
                        isolate2,
                        context,
                        promise_resolver,
                        info.index(0),
                    ))
                    .0,
                ),
            ),
            module_obj,
            imports_as_maybe_receiver(Utils::open_direct_handle_data(imports.deref().cast())),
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
    pub unsafe fn __invoke(info: Ptr<FunctionCallbackInfo<Value>>) { rt::zeroed!(Self).call(info); }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn __invoke_plain(p0: *const FunctionCallbackInfo<Value>) { Self::__invoke(Ptr::new(p0)) }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn to_fn(&self) -> Option<unsafe fn(*const FunctionCallbackInfo<Value>)> { Some(Self::__invoke_plain) }

    #[inline]
    pub unsafe fn call(&self, info: Ptr<FunctionCallbackInfo<Value>>) {
        let _scope = rt::scoped(v8_local_handle::HandleScope::new(info.get_isolate()));
        let instantiation_promise_resolver = info.data_v2().as_value().as_promise_resolver();
        instantiation_promise_resolver.reject(info.get_isolate().get_current_context(), info.index(0)).to_checked();
    }
}

/// {address_value_to_u64} as defined in the memory64 js-api spec.
/// Returns std::nullopt on error (exception or error set in the thrower), and
/// the address value otherwise.
pub unsafe fn address_value_to_u64(
    isolate: Ptr<Isolate>,
    thrower: Ptr<ErrorThrower>,
    value: DirectHandle<Object, Handle<Object>>,
    property_name: Ptr<i8>,
    address_type: AddressType,
) -> optional_2<usize> {
    match address_type {
        AddressType::I32 => {
            optional_2::<usize>::from_optional(Ptr::to(&mut enforce_uint32(property_name, value, isolate, thrower)))
        }
        AddressType::I64 => enforce_bigint_uint64(property_name, value, isolate, thrower),
    }
}

/// {address_value_to_u64} plus additional bounds checks.
pub unsafe fn address_value_to_bounded_u64(
    isolate: Ptr<Isolate>,
    thrower: Ptr<ErrorThrower>,
    value: DirectHandle<Object, Handle<Object>>,
    property_name: Ptr<i8>,
    address_type: AddressType,
    lower_bound: usize,
    upper_bound: usize,
) -> optional_2<usize> {
    let maybe_address_value = address_value_to_u64(isolate, thrower, value, property_name, address_type);
    if !maybe_address_value.to_bool() {
        return optional_2::from_nullopt_t(NULLOPT);
    }
    let address_value = *maybe_address_value.deref_mut();
    if address_value < lower_bound {
        thrower.range_error(
            c"%s: value %lu is below the lower bound %lx".p(),
            rt::va!(property_name, address_value, lower_bound),
        );
        return optional_2::from_nullopt_t(NULLOPT);
    }
    if address_value > upper_bound {
        thrower.range_error(
            c"%s: value %lu is above the upper bound %lu".p(),
            rt::va!(property_name, address_value, upper_bound),
        );
        return optional_2::from_nullopt_t(NULLOPT);
    }
    optional_2::from_value(address_value)
}

/// Returns std::nullopt on error (exception or error set in the thrower).
/// The inner optional is std::nullopt if the property did not exist, and the
/// address value otherwise.
pub unsafe fn get_optional_address_value(
    isolate: Ptr<Isolate>,
    thrower: Ptr<ErrorThrower>,
    descriptor: DirectHandle<JSReceiver>,
    property: Ptr<i8>,
    property_error_name: Ptr<i8>,
    address_type: AddressType,
    lower_bound: isize,
    upper_bound: usize,
) -> optional_3<optional_2<usize>> {
    let mut value = DirectHandle::<Object, Handle<Object>>::new();
    if !JSReceiver::get_property_str(isolate, descriptor, property).to_handle_direct_handle_direct_handle_ptr(value.p())
    {
        return optional_3::from_nullopt_t(NULLOPT);
    }
    // Web IDL: dictionary presence
    // https://heycam.github.io/webidl/#dfn-present
    if is_undefined_object(value.deref_object()) {
        // No exception, but no value either.
        return optional_3::from_value(optional_2::<usize>::new());
    }
    let maybe_address_value = address_value_to_bounded_u64(
        isolate,
        thrower,
        value,
        property_error_name,
        address_type,
        lower_bound as usize,
        upper_bound,
    );
    if !maybe_address_value.to_bool() {
        return optional_3::from_nullopt_t(NULLOPT);
    }
    optional_3::<optional_2<usize>>::from_value_usize(*maybe_address_value.deref_mut())
}

/// Fetch 'initial' or 'minimum' property from `descriptor`. If both are
/// provided, a type_error is thrown.
/// Returns std::nullopt on error (exception or error set in the thrower).
pub unsafe fn get_initial_or_minimum_property(
    isolate: Ptr<Isolate>,
    thrower: Ptr<ErrorThrower>,
    descriptor: DirectHandle<JSReceiver>,
    address_type: AddressType,
    upper_bound: usize,
) -> optional_2<usize> {
    let maybe_maybe_initial = get_optional_address_value(
        isolate,
        thrower,
        descriptor,
        c"initial".p(),
        c"Property 'initial'".p(),
        address_type,
        0,
        upper_bound,
    );
    if !maybe_maybe_initial.to_bool_2() {
        return optional_2::from_nullopt_t(NULLOPT);
    }
    let maybe_initial = *maybe_maybe_initial.deref_mut();
    if !maybe_initial.to_bool() {
        thrower.type_error(c"Property 'initial' is required".p(), rt::va!());
        return optional_2::from_nullopt_t(NULLOPT);
    }
    optional_2::from_value_2(*maybe_initial.deref_mut())
}

pub unsafe fn address_value_from_unsigned(
    isolate: Ptr<Isolate>,
    type_: AddressType,
    value: u32,
) -> DirectHandle<Object, Handle<Object>> {
    DirectHandle::from_handle(if matches!(type_, AddressType::I64) {
        cast::<Object, BigInt, _, Handle<Object>>(BigInt::from_uint64_isolate(
            isolate,
            value as usize,
            AllocationType::Young,
        ))
    } else {
        Handle::<Object>::from_handle_number(isolate.factory().new_number_from_uint_young(value))
    })
}

pub unsafe fn default_reference_value(isolate: Ptr<Isolate>, type_: ValueType) -> DirectHandle<HeapObject> {
    rt::dcheck!(type_.base.is_ref());
    // Use undefined for JS type (externref) but null for wasm types as wasm does
    // not know undefined.
    if type_.is_reference_to(generic_kind::EXTERN) {
        return DirectHandle::from_handle_undefined(isolate.factory().undefined_value());
    } else if !type_.use_wasm_null() {
        return DirectHandle::from_handle_null(isolate.factory().null_value());
    }
    DirectHandle::from_handle_wasm_null(isolate.factory().wasm_null())
}

/// Read the address type from a Memory or Table descriptor.
pub unsafe fn get_address_type(
    isolate: Ptr<Isolate>,
    descriptor: DirectHandle<JSReceiver>,
    thrower: Ptr<ErrorThrower>,
) -> optional_2<AddressType> {
    let mut address_value = DirectHandle::<Object, Handle<Object>>::new();
    if !JSReceiver::get_property_str(isolate, descriptor, c"address".p())
        .to_handle_direct_handle_direct_handle_ptr(address_value.p())
    {
        return optional_2::from_nullopt_t(NULLOPT);
    }
    if is_undefined_object(address_value.deref_object()) {
        return optional_2::from_value(AddressType::I32);
    }
    let mut address = <DirectHandle<String>>::new();
    if !Object::to_string_object_direct_handle(isolate, address_value).to_handle(address.p()) {
        return optional_2::from_nullopt_t(NULLOPT);
    }
    if address.is_equal_to_string_view::<{ EqualityType::WholeString as i32 }>(string_view::of(c"i64")) {
        return optional_2::from_value(AddressType::I64);
    }
    if address.is_equal_to_string_view::<{ EqualityType::WholeString as i32 }>(string_view::of(c"i32")) {
        return optional_2::from_value(AddressType::I32);
    }
    thrower.type_error(
        c"Unknown address type '%s'; pass 'i32' or 'i64'".p(),
        rt::va!(rt::scoped(address.to_c_string(Ptr::null())).0.get()),
    );
    optional_2::from_nullopt_t(NULLOPT)
}

/// new WebAssembly.Table(descriptor) -> WebAssembly.Table
pub unsafe fn builtin_impl_web_assembly_table(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    rt::scoped!(
        WasmJSConstructorScope,
        js_api_scope = WasmJSConstructorScope::new(isolate, c"WebAssembly.Table()".p())
    );
    let thrower = js_api_scope.thrower();
    if !check_construct_call(args, thrower, c"WebAssembly.Table".p()) {
        return js_api_scope.assert_exception();
    }
    let mut descriptor = Handle_2::<JSReceiver>::new();
    if !try_cast_object::<_, CastTraitsImpl<JSReceiver>, CastTraitsJSReceiver>(
        args.at_or_undefined(isolate, 1),
        descriptor.p(),
    ) {
        thrower.type_error(c"Argument 0 must be a table descriptor".p(), rt::va!());
        return js_api_scope.assert_exception();
    }
    // Parse the 'element' property of the `descriptor`.
    let mut value = DirectHandle::<Object, Handle<Object>>::new();
    if !JSReceiver::get_property_str(isolate, DirectHandle::from_handle(descriptor), c"element".p())
        .to_handle_direct_handle_direct_handle_ptr(value.p())
    {
        return js_api_scope.assert_exception();
    }
    let mut string = <DirectHandle<String>>::new();
    if !Object::to_string_object_direct_handle(isolate, value).to_handle(string.p()) {
        return js_api_scope.assert_exception();
    }
    let enabled_features = WasmEnabledFeatures::from_isolate(isolate);
    // The JS api uses 'anyfunc' instead of 'funcref'.
    let type_: ValueType = if string
        .is_equal_to_string_view::<{ EqualityType::WholeString as i32 }>(string_view::of(c"anyfunc"))
    {
        WASM_FUNC_REF.to_value_type()
    } else if string.is_equal_to_string_view::<{ EqualityType::WholeString as i32 }>(string_view::of(c"externref")) {
        WASM_EXTERN_REF.to_value_type()
    } else if enabled_features.has_stringref()
        && string.is_equal_to_string_view::<{ EqualityType::WholeString as i32 }>(string_view::of(c"stringref"))
    {
        WASM_STRING_REF.to_value_type()
    } else if string.is_equal_to_string_view::<{ EqualityType::WholeString as i32 }>(string_view::of(c"anyref")) {
        WASM_ANY_REF.to_value_type()
    } else if string.is_equal_to_string_view::<{ EqualityType::WholeString as i32 }>(string_view::of(c"eqref")) {
        WASM_EQ_REF.to_value_type()
    } else if string.is_equal_to_string_view::<{ EqualityType::WholeString as i32 }>(string_view::of(c"structref")) {
        WASM_STRUCT_REF.to_value_type()
    } else if string.is_equal_to_string_view::<{ EqualityType::WholeString as i32 }>(string_view::of(c"arrayref")) {
        WASM_ARRAY_REF.to_value_type()
    } else if string.is_equal_to_string_view::<{ EqualityType::WholeString as i32 }>(string_view::of(c"i31ref")) {
        WASM_I31_REF.to_value_type()
    } else {
        thrower.type_error(c"Descriptor property 'element' must be a WebAssembly reference type".p(), rt::va!());
        return js_api_scope.assert_exception();
    };
    // TODO(14616): Support shared types.
    // Parse the 'address' property of the `descriptor`.
    let maybe_address_type = get_address_type(isolate, DirectHandle::from_handle(descriptor), thrower);
    if !maybe_address_type.to_bool() {
        return js_api_scope.assert_exception();
    }
    let address_type = *maybe_address_type.deref_mut();
    // Parse the 'initial' or 'minimum' property of the `descriptor`.
    let maybe_initial = get_initial_or_minimum_property(
        isolate,
        thrower,
        DirectHandle::from_handle(descriptor),
        address_type,
        max_table_init_entries() as usize,
    );
    if !maybe_initial.to_bool() {
        return js_api_scope.assert_exception();
    }
    const { assert!(V8_MAX_WASM_TABLE_INIT_ENTRIES <= MAX_UINT32 as usize) };
    let initial = *maybe_initial.deref_mut() as u32;
    // Parse the 'maximum' property of the `descriptor`.
    let no_maximum = MAX_UINT64;
    let maybe_maybe_maximum = get_optional_address_value(
        isolate,
        thrower,
        DirectHandle::from_handle(descriptor),
        c"maximum".p(),
        c"Property 'maximum'".p(),
        address_type,
        initial as isize,
        no_maximum,
    );
    if !maybe_maybe_maximum.to_bool_2() {
        return js_api_scope.assert_exception();
    }
    let maybe_maximum = *maybe_maybe_maximum.deref_mut();
    rt::dcheck!(!type_.base.has_index()); // The JS API can't express type indices.
    let canonical_type = CanonicalValueType { base: type_.base };
    let mut initial_value = DirectHandle::<Object, Handle<Object>>::new();
    let element = DirectHandle::<Object, Handle<Object>>::from_handle(args.at_or_undefined(isolate, 2));
    if initial > 0 && args.length() >= 3 && !is_undefined_object(element.deref_object()) {
        let mut error_message = Ptr::<i8>::null();
        if !js_to_wasm_object(isolate, element, canonical_type, error_message.p())
            .to_handle_direct_handle_ptr(initial_value.p())
        {
            thrower.type_error(
                c"Argument 2 must be undefined or a value of type compatible with the type of the new table: %s.".p(),
                rt::va!(error_message),
            );
            return js_api_scope.assert_exception();
        }
    } else {
        initial_value = DirectHandle::<Object, Handle<Object>>::from_direct_handle_heap_object(
            default_reference_value(isolate, type_),
        );
        if initial > 0 && type_.is_abstract_ref() {
            match type_.generic_kind() {
                generic_kind::STRING => {
                    thrower.type_error(c"Missing initial value when creating stringref table".p(), rt::va!());
                    return js_api_scope.assert_exception();
                }
                generic_kind::STRING_VIEW_WTF8 | generic_kind::STRING_VIEW_WTF16 | generic_kind::STRING_VIEW_ITER => {
                    {
                        rt::object!(string, t = type_.name());
                        thrower.type_error(c"%s has no JS representation".p(), rt::va!(t.c_str()));
                    }
                    return js_api_scope.assert_exception();
                }
                _ => {}
            }
        }
    }
    let mut map = <DirectHandle<Map>>::new();
    if !get_derived_map(isolate, args).to_handle(map.p()) {
        return js_api_scope.assert_exception();
    }
    let mut dispatch_table = <DirectHandle<WasmDispatchTable>>::new();
    // note: unused if previous param is false
    let table_obj = WasmTableObject::make(
        isolate,
        DirectHandle::new(),
        type_,
        canonical_type,
        initial,
        maybe_maximum.has_value(),
        maybe_maximum.value_or_usize(Ptr::to(&mut 0)),
        initial_value,
        address_type,
        dispatch_table.p(),
        MaybeDirectHandle::from_direct_handle(map),
    );
    TaggedObject::from_tagged_impl(table_obj.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn WebAssemblyTable(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // new WebAssembly.Table(descriptor) -> WebAssembly.Table
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_web_assembly_table(args, isolate).ptr()
    }
}

/// new WebAssembly.Memory(descriptor) -> WebAssembly.Memory
pub unsafe fn builtin_impl_web_assembly_memory(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    rt::scoped!(
        WasmJSConstructorScope,
        js_api_scope = WasmJSConstructorScope::new(isolate, c"WebAssembly.Memory()".p())
    );
    let thrower = js_api_scope.thrower();
    if !check_construct_call(args, thrower, c"WebAssembly.Memory".p()) {
        return js_api_scope.assert_exception();
    }
    let mut descriptor = Handle_2::<JSReceiver>::new();
    if !try_cast_object::<_, CastTraitsImpl<JSReceiver>, CastTraitsJSReceiver>(
        args.at_or_undefined(isolate, 1),
        descriptor.p(),
    ) {
        thrower.type_error(c"Argument 0 must be a memory descriptor".p(), rt::va!());
        return js_api_scope.assert_exception();
    }
    // Parse the 'address' property of the `descriptor`.
    let maybe_address_type = get_address_type(isolate, DirectHandle::from_handle(descriptor), thrower);
    if !maybe_address_type.to_bool() {
        return js_api_scope.assert_exception();
    }
    let address_type = *maybe_address_type.deref_mut();
    let max_supported_pages: usize =
        if matches!(address_type, AddressType::I64) { SPEC_MAX_MEMORY64_PAGES } else { SPEC_MAX_MEMORY32_PAGES };
    // {max_supported_pages} will actually be in integer range. That's the type
    // {WasmMemoryObject::New} uses.
    const { assert!(SPEC_MAX_MEMORY32_PAGES < MAX_INT as usize) };
    const { assert!(SPEC_MAX_MEMORY64_PAGES < MAX_INT as usize) };
    // Parse the 'initial' or 'minimum' property of the `descriptor`.
    let maybe_initial = get_initial_or_minimum_property(
        isolate,
        thrower,
        DirectHandle::from_handle(descriptor),
        address_type,
        max_supported_pages,
    );
    if !maybe_initial.to_bool() {
        return js_api_scope.assert_exception();
    }
    let initial = *maybe_initial.deref_mut();
    // Parse the 'maximum' property of the `descriptor`.
    let maybe_maybe_maximum = get_optional_address_value(
        isolate,
        thrower,
        DirectHandle::from_handle(descriptor),
        c"maximum".p(),
        c"Property 'maximum'".p(),
        address_type,
        initial as isize,
        max_supported_pages,
    );
    if !maybe_maybe_maximum.to_bool_2() {
        return js_api_scope.assert_exception();
    }
    let maybe_maximum = *maybe_maybe_maximum.deref_mut();
    // Parse the 'shared' property of the `descriptor`.
    let mut value = DirectHandle::<Object, Handle<Object>>::new();
    if !JSReceiver::get_property_str(isolate, DirectHandle::from_handle(descriptor), c"shared".p())
        .to_handle_direct_handle_direct_handle_ptr(value.p())
    {
        return js_api_scope.assert_exception();
    }
    let shared = SharedFlag::new(Object::boolean_value(value.deref_object(), isolate));
    // Throw type_error if shared is true, and the descriptor has no "maximum".
    if *shared.to_ref() && !maybe_maximum.has_value() {
        thrower.type_error(c"If shared is true, maximum property should be defined.".p(), rt::va!());
        return js_api_scope.assert_exception();
    }
    let mut map = <DirectHandle<Map>>::new();
    if !get_derived_map(isolate, args).to_handle(map.p()) {
        return js_api_scope.assert_exception();
    }
    let mut memory_obj = <DirectHandle<WasmMemoryObject>>::new();
    if !WasmMemoryObject::make_i32(
        isolate,
        initial as i32,
        if maybe_maximum.to_bool() { *maybe_maximum.deref_mut() as i32 } else { WasmMemoryObject::NO_MAXIMUM },
        shared,
        address_type,
        MaybeDirectHandle::from_direct_handle(map),
    )
    .to_handle(memory_obj.p())
    {
        thrower.range_error(c"could not allocate memory".p(), rt::va!());
        return js_api_scope.assert_exception();
    }
    // The JSArrayBuffer will be allocated lazily later.
    // DCHECK(IsUndefined(memory_obj->array_buffer()));
    TaggedObject::from_tagged_impl(memory_obj.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn WebAssemblyMemory(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // new WebAssembly.Memory(descriptor) -> WebAssembly.Memory
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_web_assembly_memory(args, isolate).ptr()
    }
}

/// new WebAssembly.MemoryMapDescriptor(size) -> WebAssembly.MemoryMapDescriptor
pub unsafe fn web_assembly_memory_map_descriptor_impl(info: Ptr<FunctionCallbackInfo<Value>>) {
    check_3!(V8_FLAGS.wasm_memory_control, c"v8_flags.wasm_memory_control");
    rt::object!(js_api_scope = WasmJSApiScope::construct(info, c"WebAssembly.MemoryMapDescriptor()".p()));
    let (isolate, i_isolate, thrower) = js_api_scope.isolates_and_thrower().parts();
    if !info.is_construct_call() {
        thrower.type_error(c"WebAssembly.MemoryMapDescriptor must be invoked with 'new'".p(), rt::va!());
        return;
    }
    let size =
        enforce_uint32(c"size".p(), Utils::open_direct_handle_data(info.index(0).deref().cast()), i_isolate, thrower);
    if !size.has_value() {
        return;
    }
    let mut descriptor_obj = Local::<v8_object::Object>::new();
    if !WasmMemoryMapDescriptor::new_from_anonymous(isolate, *size.value_mut() as usize, info.this_())
        .to_local(descriptor_obj.p())
    {
        thrower.runtime_error(c"Failed to create a MemoryMapDescriptor".p(), rt::va!());
        return;
    }
    Ptr::to(&mut info.get_return_value()).set_local(descriptor_obj);
}

/// Determines the type encoded in a value type property (e.g. type reflection).
/// Returns std::nullopt if there was an exception, or the decoded type upon
/// success (set to {wasm::WASM_VOID} in case the type could not be properly
/// recognized).
pub unsafe fn get_value_type(
    isolate: Ptr<Isolate>,
    maybe: MaybeDirectHandle<Object>,
    enabled_features: WasmEnabledFeatures,
) -> optional_3<ValueType> {
    let mut value = DirectHandle::<Object, Handle<Object>>::new();
    if !maybe.to_handle_direct_handle_ptr(value.p()) {
        return optional_3::from_nullopt_t(NULLOPT);
    }
    let mut string = <DirectHandle<String>>::new();
    if !Object::to_string_object_direct_handle(isolate, value).to_handle(string.p()) {
        return optional_3::from_nullopt_t(NULLOPT);
    }
    if string.is_equal_to_string_view::<{ EqualityType::WholeString as i32 }>(string_view::of(c"i32")) {
        return optional_3::<ValueType>::from_value_independent_value_type(WASM_I32);
    } else if string.is_equal_to_string_view::<{ EqualityType::WholeString as i32 }>(string_view::of(c"f32")) {
        return optional_3::<ValueType>::from_value_independent_value_type(WASM_F32);
    } else if string.is_equal_to_string_view::<{ EqualityType::WholeString as i32 }>(string_view::of(c"i64")) {
        return optional_3::<ValueType>::from_value_independent_value_type(WASM_I64);
    } else if string.is_equal_to_string_view::<{ EqualityType::WholeString as i32 }>(string_view::of(c"f64")) {
        return optional_3::<ValueType>::from_value_independent_value_type(WASM_F64);
    } else if string.is_equal_to_string_view::<{ EqualityType::WholeString as i32 }>(string_view::of(c"v128")) {
        return optional_3::<ValueType>::from_value_independent_value_type(WASM_S128);
    } else if string.is_equal_to_string_view::<{ EqualityType::WholeString as i32 }>(string_view::of(c"externref")) {
        return optional_3::<ValueType>::from_value_independent_heap_type(WASM_EXTERN_REF);
    } else if string.is_equal_to_string_view::<{ EqualityType::WholeString as i32 }>(string_view::of(c"anyfunc")) {
        // The JS api spec uses 'anyfunc' instead of 'funcref'.
        return optional_3::<ValueType>::from_value_independent_heap_type(WASM_FUNC_REF);
    } else if string.is_equal_to_string_view::<{ EqualityType::WholeString as i32 }>(string_view::of(c"eqref")) {
        return optional_3::<ValueType>::from_value_independent_heap_type(WASM_EQ_REF);
    } else if enabled_features.has_stringref()
        && string.is_equal_to_string_view::<{ EqualityType::WholeString as i32 }>(string_view::of(c"stringref"))
    {
        return optional_3::<ValueType>::from_value_independent_heap_type(WASM_STRING_REF);
    } else if string.is_equal_to_string_view::<{ EqualityType::WholeString as i32 }>(string_view::of(c"anyref")) {
        return optional_3::<ValueType>::from_value_independent_heap_type(WASM_ANY_REF);
    } else if string.is_equal_to_string_view::<{ EqualityType::WholeString as i32 }>(string_view::of(c"structref")) {
        return optional_3::<ValueType>::from_value_independent_heap_type(WASM_STRUCT_REF);
    } else if string.is_equal_to_string_view::<{ EqualityType::WholeString as i32 }>(string_view::of(c"arrayref")) {
        return optional_3::<ValueType>::from_value_independent_heap_type(WASM_ARRAY_REF);
    } else if string.is_equal_to_string_view::<{ EqualityType::WholeString as i32 }>(string_view::of(c"i31ref")) {
        return optional_3::<ValueType>::from_value_independent_heap_type(WASM_I31_REF);
    } else if string.is_equal_to_string_view::<{ EqualityType::WholeString as i32 }>(string_view::of(c"exnref")) {
        return optional_3::<ValueType>::from_value_independent_heap_type(WASM_EXN_REF);
    }
    // Unrecognized type.
    optional_3::<ValueType>::from_value_independent_heap_type(WASM_VOID)
}

pub unsafe fn to_i32(isolate: Ptr<Isolate>, value: DirectHandle<Object, Handle<Object>>, i32_value: Ptr<i32>) -> bool {
    if !is_undefined_object(value.deref_object()) {
        let mut int32_value = DirectHandle::<Object, Handle<Object>>::new();
        if !Object::to_int32_direct_handle(isolate, value).to_handle_number(int32_value.p()) {
            return false;
        }
        *i32_value.m() = number_to_int32(int32_value.deref_object());
    }
    true
}

pub unsafe fn to_i64(
    isolate: Ptr<Isolate>,
    value: DirectHandle<Object, Handle<Object>>,
    i64_value: Ptr<isize>,
) -> bool {
    if !is_undefined_object(value.deref_object()) {
        let mut bigint_value = <DirectHandle<BigInt>>::new();
        if !BigInt::from_object_direct_handle(isolate, value).to_handle(bigint_value.p()) {
            return false;
        }
        *i64_value.m() = bigint_value.as_int64(Ptr::null());
    }
    true
}

pub unsafe fn to_f32(isolate: Ptr<Isolate>, value: DirectHandle<Object, Handle<Object>>, f32_value: Ptr<f32>) -> bool {
    if !is_undefined_object(value.deref_object()) {
        let mut number_value = DirectHandle::<Number, Handle<Number>>::new();
        if !Object::to_number_object_direct_handle(isolate, value).to_handle_direct_handle_ptr(number_value.p()) {
            return false;
        }
        *f32_value.m() = double_to_float32(Object::number_value(number_value.deref()));
    }
    true
}

pub unsafe fn to_f64(isolate: Ptr<Isolate>, value: DirectHandle<Object, Handle<Object>>, f64_value: Ptr<f64>) -> bool {
    if !is_undefined_object(value.deref_object()) {
        let mut number_value = DirectHandle::<Number, Handle<Number>>::new();
        if !Object::to_number_object_direct_handle(isolate, value).to_handle_direct_handle_ptr(number_value.p()) {
            return false;
        }
        *f64_value.m() = Object::number_value(number_value.deref());
    }
    true
}

/// new WebAssembly.Global(descriptor[, value])
pub unsafe fn builtin_impl_web_assembly_global(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    rt::scoped!(
        WasmJSConstructorScope,
        js_api_scope = WasmJSConstructorScope::new(isolate, c"WebAssembly.Global()".p())
    );
    let thrower = js_api_scope.thrower();
    if !check_construct_call(args, thrower, c"WebAssembly.Global".p()) {
        return js_api_scope.assert_exception();
    }
    let mut descriptor = Handle_2::<JSReceiver>::new();
    if !try_cast_object::<_, CastTraitsImpl<JSReceiver>, CastTraitsJSReceiver>(
        args.at_or_undefined(isolate, 1),
        descriptor.p(),
    ) {
        thrower.type_error(c"Argument 0 must be a global descriptor".p(), rt::va!());
        return js_api_scope.assert_exception();
    }
    let enabled_features = WasmEnabledFeatures::from_isolate(isolate);
    // The descriptor's 'mutable'.
    let mut value = DirectHandle::<Object, Handle<Object>>::new();
    if !JSReceiver::get_property_str(isolate, DirectHandle::from_handle(descriptor), c"mutable".p())
        .to_handle_direct_handle_direct_handle_ptr(value.p())
    {
        return js_api_scope.assert_exception();
    }
    let is_mutable = Object::boolean_value(value.deref_object(), isolate);
    if is_mutable {
        isolate.count_usage(UseCounterFeature::WasmMutableGlobals);
    }
    // The descriptor's type, called 'value'. It is called 'value' because this
    // descriptor is planned to be reused as the global's type for reflection,
    // so calling it 'type' is redundant.
    let maybe = MaybeDirectHandle::from_maybe_handle(JSReceiver::get_property_str(
        isolate,
        DirectHandle::from_handle(descriptor),
        c"value".p(),
    ));
    let maybe_type = get_value_type(isolate, maybe, enabled_features);
    if !maybe_type.to_bool() {
        return js_api_scope.assert_exception();
    }
    let type_ = *maybe_type.deref_mut_2();
    if WASM_VOID.eq(type_) {
        thrower.type_error(c"Descriptor property 'value' must be a WebAssembly type".p(), rt::va!());
        return js_api_scope.assert_exception();
    }
    // Convert value to a WebAssembly value, the default value is 0.
    let value_arg = DirectHandle::<Object, Handle<Object>>::from_handle(args.at_or_undefined(isolate, 2));
    let mut i32_value: i32 = 0;
    let mut i64_value: isize = 0;
    let mut f32_value: f32 = 0.0;
    let mut f64_value: f64 = 0.0;
    let mut ref_value = DirectHandle::<Object, Handle<Object>>::new();
    let on = type_.kind();
    match on {
        ValueKind::I32 => {
            if !to_i32(isolate, value_arg, i32_value.p()) {
                return js_api_scope.assert_exception();
            }
        }
        ValueKind::I64 => {
            if !to_i64(isolate, value_arg, i64_value.p()) {
                return js_api_scope.assert_exception();
            }
        }
        ValueKind::F32 => {
            if !to_f32(isolate, value_arg, f32_value.p()) {
                return js_api_scope.assert_exception();
            }
        }
        ValueKind::F64 => {
            if !to_f64(isolate, value_arg, f64_value.p()) {
                return js_api_scope.assert_exception();
            }
        }
        ValueKind::Ref | ValueKind::RefNull => {
            if on == ValueKind::Ref {
                if args.length() < 3 {
                    thrower.type_error(c"Non-defaultable global needs initial value".p(), rt::va!());
                    return js_api_scope.assert_exception();
                }
            }
            // We need the wasm default value {null} over {undefined}.
            if args.length() < 3 {
                ref_value = DirectHandle::<Object, Handle<Object>>::from_direct_handle_heap_object(
                    default_reference_value(isolate, type_),
                );
            } else {
                let mut error_message = Ptr::<i8>::null();
                // While the JS API generally allows indexed types, it currently has
                // no way to specify such types in `new WebAssembly.Global(...)`.
                // TODO(14034): Fix this if that changes.
                rt::dcheck!(!type_.base.has_index());
                let canonical_type = CanonicalValueType { base: type_.base };
                if !js_to_wasm_object(isolate, value_arg, canonical_type, error_message.p())
                    .to_handle_direct_handle_ptr(ref_value.p())
                {
                    thrower.type_error(c"%s".p(), rt::va!(error_message));
                    return js_api_scope.assert_exception();
                }
            }
        }
        ValueKind::S128 => {
            thrower.type_error(c"A global of type 'v128' cannot be created in JavaScript".p(), rt::va!());
            return js_api_scope.assert_exception();
        }
        ValueKind::I8 | ValueKind::I16 | ValueKind::F16 | ValueKind::Void | ValueKind::Top | ValueKind::Bottom => {
            unreachable!();
        }
    }
    let mut map = <DirectHandle<Map>>::new();
    if !get_derived_map(isolate, args).to_handle(map.p()) {
        return js_api_scope.assert_exception();
    }
    let offset: u32 = 0;
    let maybe_global_obj = WasmGlobalObject::make(
        isolate,
        DirectHandle::new(),
        MaybeDirectHandle::new(),
        type_,
        offset as i32,
        is_mutable,
        MaybeDirectHandle::from_direct_handle(map),
    );
    let mut global_obj = <DirectHandle<WasmGlobalObject>>::new();
    if !maybe_global_obj.to_handle(global_obj.p()) {
        return js_api_scope.assert_exception();
    }
    match type_.kind() {
        ValueKind::I32 => {
            global_obj.set_i32(i32_value);
        }
        ValueKind::I64 => {
            global_obj.set_i64(i64_value);
        }
        ValueKind::F32 => {
            global_obj.set_f32(f32_value);
        }
        ValueKind::F64 => {
            global_obj.set_f64(f64_value);
        }
        ValueKind::Ref | ValueKind::RefNull => {
            global_obj.set_ref(ref_value);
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
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // new WebAssembly.Global(descriptor[, value])
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_web_assembly_global(args, isolate).ptr()
    }
}

pub unsafe fn get_iterable_length(isolate: Ptr<Isolate>, iterable: DirectHandle<JSReceiver>) -> u32 {
    let mut property = DirectHandle::<Object, Handle<Object>>::new();
    if !JSReceiver::get_property(
        isolate,
        iterable,
        DirectHandle::from_handle_internalized_string(isolate.factory().length_string()),
    )
    .to_handle_direct_handle_direct_handle_ptr(property.p())
    {
        return MAX_UINT32;
    }
    let mut length: u32 = 0;
    if Object::to_array_index(property.deref_object(), length.p()) {
        return length;
    }
    if is_smi_object(property.deref_object()) {
        return MAX_UINT32;
    }
    let mut length_str = <DirectHandle<String>>::new();
    if !Object::to_string_object_direct_handle(isolate, property).to_handle(length_str.p()) {
        return MAX_UINT32;
    }
    if !length_str.as_array_index(length.p()) {
        return MAX_UINT32;
    }
    rt::dcheck!(MAX_UINT32 != length);
    length
}

/// WebAssembly.Tag
pub unsafe fn builtin_impl_web_assembly_tag(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    rt::scoped!(WasmJSConstructorScope, js_api_scope = WasmJSConstructorScope::new(isolate, c"WebAssembly.Tag()".p()));
    let thrower = js_api_scope.thrower();
    if !check_construct_call(args, thrower, c"WebAssembly.Tag".p()) {
        return js_api_scope.assert_exception();
    }
    let mut event_type = Handle_2::<JSReceiver>::new();
    if !try_cast_object::<_, CastTraitsImpl<JSReceiver>, CastTraitsJSReceiver>(
        args.at_or_undefined(isolate, 1),
        event_type.p(),
    ) {
        thrower.type_error(c"Argument 0 must be a tag type".p(), rt::va!());
        return js_api_scope.assert_exception();
    }
    let enabled_features = WasmEnabledFeatures::from_isolate(isolate);
    // Load the 'parameters' property of the event type.
    let mut parameters_value = DirectHandle::<Object, Handle<Object>>::new();
    if !JSReceiver::get_property_str(isolate, DirectHandle::from_handle(event_type), c"parameters".p())
        .to_handle_direct_handle_direct_handle_ptr(parameters_value.p())
    {
        return js_api_scope.assert_exception();
    }
    let mut parameters = <DirectHandle<JSReceiver>>::new();
    if !try_cast_direct_handle::<
        _,
        _,
        _,
        _,
        TaggedObject,
        CastTraitsImpl<JSReceiver>,
        CastTraitsJSReceiver,
        CastTraitsJSReceiver,
        (),
        _,
        _,
    >(parameters_value, parameters.p())
    {
        thrower.type_error(c"Argument 0 must be a tag type with 'parameters'".p(), rt::va!());
        return js_api_scope.assert_exception();
    }
    let parameters_len = get_iterable_length(isolate, parameters);
    if parameters_len == MAX_UINT32 {
        thrower.type_error(c"Argument 0 contains parameters without 'length'".p(), rt::va!());
        return js_api_scope.assert_exception();
    }
    if parameters_len as usize > V8_MAX_WASM_FUNCTION_PARAMS {
        thrower.type_error(c"Argument 0 contains too many parameters".p(), rt::va!());
        return js_api_scope.assert_exception();
    }
    // Decode the tag type and construct a signature.
    rt::scoped!(vector<ValueType, allocator<ValueType>>, param_types = vector::with_n_and_value_2(parameters_len as usize, Ptr::to(&mut WASM_VOID.to_value_type())));
    for i in 0..parameters_len {
        let type_ = param_types.index_mut(i as usize);
        let maybe = MaybeDirectHandle::from_maybe_handle(JSReceiver::get_element(isolate, parameters, i));
        let maybe_type = get_value_type(isolate, maybe, enabled_features);
        if !maybe_type.to_bool() {
            return js_api_scope.assert_exception();
        }
        *type_.m() = *maybe_type.deref_mut_2();
        if WASM_VOID.eq(*type_) {
            thrower.type_error(c"Argument 0 parameter type at index #%u must be a value type".p(), rt::va!(i));
            return js_api_scope.assert_exception();
        }
    }
    let sig = FunctionSig::new(0, parameters_len as usize, param_types.data_mut());
    // Set the tag index to 0. It is only used for debugging purposes, and has no
    // meaningful value when declared outside of a wasm module.
    let tag = WasmExceptionTag::make(isolate, 0);
    let type_index = get_wasm_engine().type_canonicalizer().add_recursive_group(sig.p());
    let mut map = <DirectHandle<Map>>::new();
    if !get_derived_map(isolate, args).to_handle(map.p()) {
        return js_api_scope.assert_exception();
    }
    TaggedObject::from_tagged_impl(
        WasmTagObject::make(
            isolate,
            sig.p(),
            type_index,
            <DirectHandle<HeapObject>>::from_direct_handle_wasm_exception_tag(tag),
            DirectHandle::new(),
            MaybeDirectHandle::from_direct_handle(map),
        )
        .deref()
        .base
        .base,
    )
}

impl CppBuiltin {
    pub unsafe fn WebAssemblyTag(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // WebAssembly.Tag
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_web_assembly_tag(args, isolate).ptr()
    }
}

pub unsafe fn encode_exception_values(
    isolate: Ptr<Isolate>,
    signature: Ptr<CanonicalSig>,
    tag_object: DirectHandle<WasmTagObject>,
    arg: DirectHandle<Object, Handle<Object>>,
    thrower: Ptr<ErrorThrower>,
    values_out: DirectHandle<fixed_array::FixedArray>,
) -> bool {
    let mut index: u32 = 0;
    let mut values = <DirectHandle<JSReceiver>>::new();
    if !try_cast_direct_handle::<
        _,
        _,
        _,
        _,
        TaggedObject,
        CastTraitsImpl<JSReceiver>,
        CastTraitsJSReceiver,
        CastTraitsJSReceiver,
        (),
        _,
        _,
    >(arg, values.p())
    {
        thrower.type_error(c"Exception values must be an iterable object".p(), rt::va!());
        return false;
    }
    let length = get_iterable_length(isolate, values);
    if length == MAX_UINT32 {
        thrower.type_error(c"Exception values argument has no length".p(), rt::va!());
        return false;
    }
    if length as usize != signature.parameter_count() {
        thrower.type_error(c"Number of exception values does not match signature length".p(), rt::va!());
        return false;
    }
    let mut param_idx: usize = 0;
    while param_idx < signature.parameter_count() {
        const { assert!(V8_MAX_WASM_FUNCTION_PARAMS <= MAX_UINT32 as usize) };
        let mut value = DirectHandle::<Object, Handle<Object>>::new();
        if !JSReceiver::get_element(isolate, values, param_idx as u32)
            .to_handle_direct_handle_direct_handle_ptr(value.p())
        {
            return false;
        }
        let type_ = signature.get_param(param_idx);
        match type_.kind() {
            ValueKind::I32 => {
                let mut i32_: i32 = 0;
                if !to_i32(isolate, value, i32_.p()) {
                    return false;
                }
                encode_i32_exception_value(values_out, index.p(), i32_ as u32);
            }
            ValueKind::I64 => {
                let mut i64_: isize = 0;
                if !to_i64(isolate, value, i64_.p()) {
                    return false;
                }
                encode_i64_exception_value(values_out, index.p(), i64_ as usize);
            }
            ValueKind::F32 => {
                let mut f32_: f32 = 0.0;
                if !to_f32(isolate, value, f32_.p()) {
                    return false;
                }
                let mut i32_ = bit_cast::<i32, _>(f32_.p());
                encode_i32_exception_value(values_out, index.p(), i32_ as u32);
            }
            ValueKind::F64 => {
                let mut f64_: f64 = 0.0;
                if !to_f64(isolate, value, f64_.p()) {
                    return false;
                }
                let mut i64_ = bit_cast::<isize, _>(f64_.p());
                encode_i64_exception_value(values_out, index.p(), i64_ as usize);
            }
            ValueKind::Ref | ValueKind::RefNull => {
                let mut error_message = Ptr::<i8>::null();
                if !js_to_wasm_object(isolate, value, type_, error_message.p()).to_handle_direct_handle_ptr(value.p()) {
                    thrower.type_error(c"%s".p(), rt::va!(error_message));
                    return false;
                }
                values_out.set_value(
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
                thrower.type_error(c"Invalid type v128".p(), rt::va!());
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
pub unsafe fn builtin_impl_web_assembly_exception(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    rt::scoped!(
        WasmJSConstructorScope,
        js_api_scope = WasmJSConstructorScope::new(isolate, c"WebAssembly.Exception()".p())
    );
    let thrower = js_api_scope.thrower();
    if !check_construct_call(args, thrower, c"WebAssembly.Exception".p()) {
        return js_api_scope.assert_exception();
    }
    let arg0 = DirectHandle::<Object, Handle<Object>>::from_handle(args.at_or_undefined(isolate, 1));
    if !is_wasm_tag_object(arg0.deref_object()) {
        thrower.type_error(c"Argument 0 must be a WebAssembly tag".p(), rt::va!());
        return js_api_scope.assert_exception();
    }
    let tag_object = cast::<WasmTagObject, Object, _, DirectHandle<WasmTagObject>>(arg0);
    let tag = <DirectHandle<WasmExceptionTag>>::with_object(
        cast::<WasmExceptionTag, HeapObject, _, Tagged<WasmExceptionTag>>(tag_object.tag()),
        isolate,
    );
    let js_tag = cast::<WasmTagObject, JSObject, _, Tagged<WasmTagObject>>(isolate.context().wasm_js_tag());
    if tag.deref().base.base.eq(js_tag.tag().base) {
        thrower.type_error(c"Argument 0 cannot be WebAssembly.JSTag".p(), rt::va!());
        return js_api_scope.assert_exception();
    }
    let sig = get_type_canonicalizer().lookup_function_signature(CanonicalTypeIndex {
        base: TypeIndex { index: tag_object.canonical_type_index() as u32 },
    });
    if sig.return_count() != 0 {
        thrower.type_error(c"Invalid WebAssembly tag (return values not permitted in Exception tag)".p(), rt::va!());
        return js_api_scope.assert_exception();
    }
    let size = WasmExceptionPackage::get_encoded_size(sig);
    let values = <DirectHandle<fixed_array::FixedArray>>::from_handle(isolate.factory().new_fixed_array(
        size,
        AllocationType::Young,
        AllocationHint::new(),
    ));
    let arg1 = DirectHandle::<Object, Handle<Object>>::from_handle(args.at_or_undefined(isolate, 2));
    if !encode_exception_values(isolate, sig, tag_object, arg1, thrower, values) {
        return js_api_scope.assert_exception();
    }
    // Third argument: optional ExceptionOption ({traceStack: <bool>}).
    let arg2 = DirectHandle::<Object, Handle<Object>>::from_handle(args.at_or_undefined(isolate, 3));
    if !is_null_or_undefined(arg2.deref_object()) && !is_js_receiver(arg2.deref_object()) {
        thrower.type_error(c"Argument 2 is not an object".p(), rt::va!());
        return js_api_scope.assert_exception();
    }
    let mut trace_stack = false;
    let mut trace_stack_obj = <DirectHandle<JSReceiver>>::new();
    if try_cast_direct_handle::<
        _,
        _,
        _,
        _,
        TaggedObject,
        CastTraitsImpl<JSReceiver>,
        CastTraitsJSReceiver,
        CastTraitsJSReceiver,
        (),
        _,
        _,
    >(arg2, trace_stack_obj.p())
    {
        let mut trace_stack_value = DirectHandle::<Object, Handle<Object>>::new();
        if !JSReceiver::get_property_str(isolate, trace_stack_obj, c"traceStack".p())
            .to_handle_direct_handle_direct_handle_ptr(trace_stack_value.p())
        {
            return js_api_scope.assert_exception();
        }
        trace_stack = Object::boolean_value(trace_stack_value.deref_object(), isolate);
    }
    let mut map = <DirectHandle<Map>>::new();
    if !get_derived_map(isolate, args).to_handle(map.p()) {
        return js_api_scope.assert_exception();
    }
    let runtime_exception =
        WasmExceptionPackage::make_fixed_array(isolate, tag, values, MaybeDirectHandle::from_direct_handle(map));
    if trace_stack {
        // Skip frames up to and including `new.target` (to exclude the
        // WebAssembly.Exception constructor and any subclass constructors), or
        // just the top builtin frame if `new.target` is not a JSFunction (e.g. a
        // Proxy).
        let caller = Handle::<Object>::from_handle(args.new_target());
        let mode: FrameSkipMode = if is_js_function(caller.deref_object()) {
            FrameSkipMode::SKIP_UNTIL_SEEN
        } else {
            FrameSkipMode::SKIP_FIRST
        };
        let mut capture_result = DirectHandle::<Object, Handle<Object>>::new();
        if !ErrorUtils::capture_stack_trace(
            isolate,
            DirectHandle::from_direct_handle_wasm_exception_package(runtime_exception),
            mode,
            caller,
        )
        .to_handle_direct_handle_direct_handle_ptr(capture_result.p())
        {
            return js_api_scope.assert_exception();
        }
    }
    TaggedObject::from_tagged_impl(runtime_exception.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn WebAssemblyException(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // WebAssembly.Exception
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_web_assembly_exception(args, isolate).ptr()
    }
}

/// WebAssembly.promising(Function) -> Function
pub unsafe fn web_assembly_promising(info: Ptr<FunctionCallbackInfo<Value>>) {
    rt::object!(js_api_scope = WasmJSApiScope::construct(info, c"WebAssembly.promising()".p()));
    let pair { first: isolate, second: thrower } = js_api_scope.isolate_and_thrower();
    isolate.count_usage(UseCounterFeature::WasmJavaScriptPromiseIntegration);
    let arg0 = Utils::open_direct_handle_data(info.index(0).deref().cast());
    if !is_callable(arg0.deref_object()) {
        thrower.type_error(c"Argument 0 must be a function".p(), rt::va!());
        return;
    }
    let callable = cast::<JSReceiver, Object, _, DirectHandle<JSReceiver>>(arg0);
    if !WasmExportedFunction::is_wasm_exported_function(TaggedObject::from_tagged_impl(callable.deref().base.base)) {
        thrower.type_error(c"Argument 0 must be a WebAssembly exported function".p(), rt::va!());
        return;
    }
    let wasm_exported_function =
        cast::<WasmExportedFunction, JSReceiver, _, Tagged<WasmExportedFunction>>(callable.deref());
    let data = <DirectHandle<WasmExportedFunctionData>>::with_object(
        wasm_exported_function.shared().wasm_exported_function_data(),
        isolate,
    );
    let result = new_promising_wasm_function(isolate, data);
    Ptr::to(&mut info.get_return_value())
        .set_local(Utils::to_local_js_object(cast::<JSObject, JSFunction, _, _>(result)));
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn web_assembly_promising_plain(p0: *const FunctionCallbackInfo<Value>) {
    web_assembly_promising(Ptr::new(p0))
}

/// WebAssembly.Suspending(Function) -> Suspending
pub unsafe fn builtin_impl_web_assembly_suspending(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    rt::scoped!(
        WasmJSConstructorScope,
        js_api_scope = WasmJSConstructorScope::new(isolate, c"WebAssembly.Suspending()".p())
    );
    let thrower = js_api_scope.thrower();
    isolate.count_usage(UseCounterFeature::WasmJavaScriptPromiseIntegration);
    if !check_construct_call(args, thrower, c"WebAssembly.Suspending".p()) {
        return js_api_scope.assert_exception();
    }
    let arg0 = DirectHandle::<Object, Handle<Object>>::from_handle(args.at_or_undefined(isolate, 1));
    if !is_callable(arg0.deref_object()) {
        thrower.type_error(c"Argument 0 must be a function".p(), rt::va!());
        return js_api_scope.assert_exception();
    }
    let callable = cast::<JSReceiver, Object, _, DirectHandle<JSReceiver>>(arg0);
    if WasmExportedFunction::is_wasm_exported_function(TaggedObject::from_tagged_impl(callable.deref().base.base)) {
        thrower.type_error(c"Argument 0 must not be a WebAssembly function".p(), rt::va!());
        return js_api_scope.assert_exception();
    }
    let mut map = <DirectHandle<Map>>::new();
    if !get_derived_map(isolate, args).to_handle(map.p()) {
        return js_api_scope.assert_exception();
    }
    TaggedObject::from_tagged_impl(
        WasmSuspendingObject::make(isolate, callable, MaybeDirectHandle::from_direct_handle(map)).deref().base.base,
    )
}

impl CppBuiltin {
    pub unsafe fn WebAssemblySuspending(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // WebAssembly.Suspending(Function) -> Suspending
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_web_assembly_suspending(args, isolate).ptr()
    }
}

pub static NAME_WASM_GLOBAL_OBJECT: rt::Const<Ptr<i8>> = rt::Const::new(Ptr::new(c"WebAssembly.Global".as_ptr()));

pub static NAME_WASM_MEMORY_OBJECT: rt::Const<Ptr<i8>> = rt::Const::new(Ptr::new(c"WebAssembly.Memory".as_ptr()));

pub static NAME_WASM_INSTANCE_OBJECT: rt::Const<Ptr<i8>> = rt::Const::new(Ptr::new(c"WebAssembly.Instance".as_ptr()));

pub static NAME_WASM_TABLE_OBJECT: rt::Const<Ptr<i8>> = rt::Const::new(Ptr::new(c"WebAssembly.Table".as_ptr()));

pub static NAME_WASM_EXCEPTION_PACKAGE: rt::Const<Ptr<i8>> =
    rt::Const::new(Ptr::new(c"WebAssembly.Exception".as_ptr()));

pub unsafe fn web_assembly_instance_get_exports_impl(info: Ptr<FunctionCallbackInfo<Value>>) {
    rt::object!(js_api_scope = WasmJSApiScope::construct(info, c"WebAssembly.Instance.exports()".p()));
    let pair { first: isolate, second: thrower } = js_api_scope.isolate_and_thrower();
    let this_arg = DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_receiver(
        Utils::open_direct_handle_object(info.this_().deref()),
    );
    if !is_wasm_instance_object(this_arg.deref_object()) {
        thrower.type_error(c"Receiver is not a %s".p(), rt::va!(*NAME_WASM_INSTANCE_OBJECT.p()));
        return;
    }
    let receiver = cast::<WasmInstanceObject, Object, _, DirectHandle<WasmInstanceObject>>(this_arg);
    let exports_object = <DirectHandle<JSObject>>::with_object(
        cast::<JSObject, JSObject, _, Tagged<JSObject>>(receiver.exports_object()),
        isolate,
    );
    Ptr::to(&mut info.get_return_value()).set_local(Utils::to_local_js_object(exports_object));
}

pub unsafe fn web_assembly_table_get_length_impl(info: Ptr<FunctionCallbackInfo<Value>>) {
    rt::object!(js_api_scope = WasmJSApiScope::construct(info, c"WebAssembly.Table.length()".p()));
    let pair { first: isolate, second: thrower } = js_api_scope.isolate_and_thrower();
    let this_arg = DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_receiver(
        Utils::open_direct_handle_object(info.this_().deref()),
    );
    if !is_wasm_table_object(this_arg.deref_object()) {
        thrower.type_error(c"Receiver is not a %s".p(), rt::va!(*NAME_WASM_TABLE_OBJECT.p()));
        return;
    }
    let receiver = cast::<WasmTableObject, Object, _, DirectHandle<WasmTableObject>>(this_arg);
    let length = receiver.current_length();
    rt::dcheck!(0 <= length);
    Ptr::to(&mut info.get_return_value()).set_local(Utils::to_local_object(address_value_from_unsigned(
        isolate,
        receiver.address_type(),
        length as u32,
    )));
}

/// WebAssembly.Table.grow(num, init_value = null) -> num
pub unsafe fn web_assembly_table_grow_impl(info: Ptr<FunctionCallbackInfo<Value>>) {
    rt::object!(js_api_scope = WasmJSApiScope::construct(info, c"WebAssembly.Table.grow()".p()));
    let pair { first: isolate, second: thrower } = js_api_scope.isolate_and_thrower();
    let this_arg = DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_receiver(
        Utils::open_direct_handle_object(info.this_().deref()),
    );
    if !is_wasm_table_object(this_arg.deref_object()) {
        thrower.type_error(c"Receiver is not a %s".p(), rt::va!(*NAME_WASM_TABLE_OBJECT.p()));
        return;
    }
    let receiver = cast::<WasmTableObject, Object, _, DirectHandle<WasmTableObject>>(this_arg);
    let maybe_grow_by = address_value_to_u64(
        isolate,
        thrower,
        Utils::open_direct_handle_data(info.index(0).deref().cast()),
        c"Argument 0".p(),
        receiver.address_type(),
    );
    if !maybe_grow_by.to_bool() {
        return;
    }
    let grow_by = *maybe_grow_by.deref_mut();
    let mut init_value: DirectHandle<Object, Handle<Object>>;
    if info.length() >= 2 {
        init_value = Utils::open_direct_handle_data(info.index(1).deref().cast());
        let mut error_message = Ptr::<i8>::null();
        if !WasmTableObject::js_to_wasm_element(isolate, receiver, init_value, error_message.p())
            .to_handle_direct_handle_ptr(init_value.p())
        {
            thrower.type_error(c"Argument 1 is invalid: %s".p(), rt::va!(error_message));
            return;
        }
    } else if receiver.unsafe_type().is_non_nullable() {
        thrower.type_error(c"Argument 1 must be specified for non-nullable element type".p(), rt::va!());
        return;
    } else {
        init_value = DirectHandle::<Object, Handle<Object>>::from_direct_handle_heap_object(default_reference_value(
            isolate,
            receiver.unsafe_type(),
        ));
    }
    const { assert!(V8_MAX_WASM_TABLE_SIZE <= MAX_UINT32 as usize) };
    let dispatch_table = <DirectHandle<WasmDispatchTable>>::with_object(
        receiver.trusted_dispatch_table(IsolateForSandbox::from_isolate(isolate)),
        isolate,
    );
    let old_size: i32 = if grow_by > max_table_size() as usize {
        -1
    } else {
        WasmTableObject::grow(isolate, receiver, dispatch_table, grow_by as u32, init_value)
    };
    if old_size < 0 {
        thrower.range_error(c"failed to grow table by %lu".p(), rt::va!(grow_by));
        return;
    }
    Ptr::to(&mut info.get_return_value()).set_local(Utils::to_local_object(address_value_from_unsigned(
        isolate,
        receiver.address_type(),
        old_size as u32,
    )));
}

pub unsafe fn wasm_object_to_js_return_value(
    return_value: Ptr<ReturnValue<Value>>,
    value: DirectHandle<Object, Handle<Object>>,
    unsafe_type: ValueTypeBase,
    isolate: Ptr<Isolate>,
    thrower: Ptr<ErrorThrower>,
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
                    rt::object!(string, t = unsafe_type.name());
                    thrower.type_error(c"invalid type %s".p(), rt::va!(t.c_str()));
                }
                return false;
            }
            _ => {}
        }
    } else if unsafe_type.has_index() && matches!(unsafe_type.ref_type_kind(), RefTypeKind::Cont) {
        {
            rt::object!(string, t = unsafe_type.name());
            thrower.type_error(c"invalid type %s".p(), rt::va!(t.c_str()));
        }
        return false;
    }
    return_value.set_local(Utils::to_local_object(wasm_to_js_object(
        isolate,
        value,
        UnshareStringsMode::UnshareStrings,
    )));
    true
}

/// WebAssembly.Table.get(num) -> any
pub unsafe fn web_assembly_table_get_impl(info: Ptr<FunctionCallbackInfo<Value>>) {
    rt::object!(js_api_scope = WasmJSApiScope::construct(info, c"WebAssembly.Table.get()".p()));
    let pair { first: isolate, second: thrower } = js_api_scope.isolate_and_thrower();
    let this_arg = DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_receiver(
        Utils::open_direct_handle_object(info.this_().deref()),
    );
    if !is_wasm_table_object(this_arg.deref_object()) {
        thrower.type_error(c"Receiver is not a %s".p(), rt::va!(*NAME_WASM_TABLE_OBJECT.p()));
        return;
    }
    let receiver = cast::<WasmTableObject, Object, _, DirectHandle<WasmTableObject>>(this_arg);
    let maybe_address = address_value_to_u64(
        isolate,
        thrower,
        Utils::open_direct_handle_data(info.index(0).deref().cast()),
        c"Argument 0".p(),
        receiver.address_type(),
    );
    if !maybe_address.to_bool() {
        return;
    }
    let address = *maybe_address.deref_mut();
    if address > MAX_UINT32 as usize || !receiver.is_in_bounds(address as u32) {
        {
            rt::object!(string, t_2 = receiver.unsafe_type().name());
            thrower.range_error(
                c"invalid address %lu in %s table of size %d".p(),
                rt::va!(address, t_2.c_str(), receiver.current_length()),
            );
        }
        return;
    }
    let result = WasmTableObject::get(isolate, receiver, address as u32);
    let mut return_value = info.get_return_value();
    if !wasm_object_to_js_return_value(return_value.p(), result, receiver.unsafe_type().base, isolate, thrower) {}
}

/// WebAssembly.Table.set(num, any)
pub unsafe fn web_assembly_table_set_impl(info: Ptr<FunctionCallbackInfo<Value>>) {
    rt::object!(js_api_scope = WasmJSApiScope::construct(info, c"WebAssembly.Table.set()".p()));
    let pair { first: isolate, second: thrower } = js_api_scope.isolate_and_thrower();
    let this_arg = DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_receiver(
        Utils::open_direct_handle_object(info.this_().deref()),
    );
    if !is_wasm_table_object(this_arg.deref_object()) {
        thrower.type_error(c"Receiver is not a %s".p(), rt::va!(*NAME_WASM_TABLE_OBJECT.p()));
        return;
    }
    let table_object = cast::<WasmTableObject, Object, _, DirectHandle<WasmTableObject>>(this_arg);
    let maybe_address = address_value_to_u64(
        isolate,
        thrower,
        Utils::open_direct_handle_data(info.index(0).deref().cast()),
        c"Argument 0".p(),
        table_object.address_type(),
    );
    if !maybe_address.to_bool() {
        return;
    }
    let address = *maybe_address.deref_mut();
    if address > MAX_UINT32 as usize || !table_object.is_in_bounds(address as u32) {
        {
            rt::object!(string, t_2 = table_object.unsafe_type().name());
            thrower.range_error(
                c"invalid address %lu in %s table of size %d".p(),
                rt::va!(address, t_2.c_str(), table_object.current_length()),
            );
        }
        return;
    }
    let mut element: DirectHandle<Object, Handle<Object>>;
    if info.length() >= 2 {
        element = Utils::open_direct_handle_data(info.index(1).deref().cast());
        let mut error_message = Ptr::<i8>::null();
        if !WasmTableObject::js_to_wasm_element(isolate, table_object, element, error_message.p())
            .to_handle_direct_handle_ptr(element.p())
        {
            thrower.type_error(c"Argument 1 is invalid for table: %s".p(), rt::va!(error_message));
            return;
        }
    } else if table_object.unsafe_type().is_defaultable() {
        element = DirectHandle::<Object, Handle<Object>>::from_direct_handle_heap_object(default_reference_value(
            isolate,
            table_object.unsafe_type(),
        ));
    } else {
        {
            rt::object!(string, t_2 = table_object.unsafe_type().name());
            thrower.type_error(c"Table of non-defaultable type %s needs explicit element".p(), rt::va!(t_2.c_str()));
        }
        return;
    }
    let dispatch_table = <DirectHandle<WasmDispatchTable>>::with_object(
        table_object.trusted_dispatch_table(IsolateForSandbox::from_isolate(isolate)),
        isolate,
    );
    WasmTableObject::set(isolate, table_object, dispatch_table, address as u32, element);
}

/// WebAssembly.MemoryMapDescriptor.map()
pub unsafe fn web_assembly_memory_map_descriptor_map_impl(info: Ptr<FunctionCallbackInfo<Value>>) {
    check_3!(V8_FLAGS.wasm_memory_control, c"v8_flags.wasm_memory_control");
    rt::object!(js_api_scope = WasmJSApiScope::construct(info, c"WebAssembly.MemoryMapDescriptor.map()".p()));
    let (isolate, i_isolate, thrower) = js_api_scope.isolates_and_thrower().parts();
    let descriptor = v8_object::Object::unwrap_2::<28418, WasmMemoryMapDescriptor>(isolate, Ptr::to(&mut info.this_()));
    if descriptor.is_null() {
        thrower.type_error(c"Incompatible receiver, expected WebAssembly.MemoryMapDescriptor".p(), rt::va!());
        return;
    }
    let memory_param = Utils::open_direct_handle_data(info.index(0).deref().cast());
    if !is_wasm_memory_object(memory_param.deref_object()) {
        thrower.type_error(c"Parameter is not a WebAssembly.Memory".p(), rt::va!());
        return;
    }
    let memory = cast::<WasmMemoryObject, Object, _, DirectHandle<WasmMemoryObject>>(memory_param);
    let offset = enforce_uint32(
        c"Argument 1".p(),
        Utils::open_direct_handle_data(info.index(1).deref().cast()),
        i_isolate,
        thrower,
    );
    if !offset.has_value() {
        return;
    }
    let mapped_size = descriptor.map(isolate, memory, *offset.value_mut() as usize);
    if mapped_size == 0 {
        thrower.runtime_error(c"Failed to map the MemoryMapDescriptor to WebAssembly memory.".p(), rt::va!());
        return;
    }
    Ptr::to(&mut info.get_return_value()).set_isize(mapped_size as isize);
}

/// WebAssembly.MemoryMapDescriptor.unmap()
pub unsafe fn web_assembly_memory_map_descriptor_unmap_impl(info: Ptr<FunctionCallbackInfo<Value>>) {
    check_3!(V8_FLAGS.wasm_memory_control, c"v8_flags.wasm_memory_control");
    rt::object!(js_api_scope = WasmJSApiScope::construct(info, c"WebAssembly.MemoryMapDescriptor.unmap()".p()));
    let (isolate, _, thrower) = js_api_scope.isolates_and_thrower().parts();
    let descriptor = v8_object::Object::unwrap_2::<28418, WasmMemoryMapDescriptor>(isolate, Ptr::to(&mut info.this_()));
    if descriptor.is_null() {
        thrower.type_error(c"Incompatible receiver, expected WebAssembly.MemoryMapDescriptor".p(), rt::va!());
        return;
    }
    if !descriptor.unmap(isolate) {
        thrower.range_error(c"Failed to unmap the MemoryMapDescriptor.".p(), rt::va!());
    }
}

/// WebAssembly.Memory.grow(num) -> num
pub unsafe fn web_assembly_memory_grow_impl(info: Ptr<FunctionCallbackInfo<Value>>) {
    rt::object!(js_api_scope = WasmJSApiScope::construct(info, c"WebAssembly.Memory.grow()".p()));
    let pair { first: isolate, second: thrower } = js_api_scope.isolate_and_thrower();
    let this_arg = DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_receiver(
        Utils::open_direct_handle_object(info.this_().deref()),
    );
    if !is_wasm_memory_object(this_arg.deref_object()) {
        thrower.type_error(c"Receiver is not a %s".p(), rt::va!(*NAME_WASM_MEMORY_OBJECT.p()));
        return;
    }
    let receiver = cast::<WasmMemoryObject, Object, _, DirectHandle<WasmMemoryObject>>(this_arg);
    let maybe_delta_pages = address_value_to_u64(
        isolate,
        thrower,
        Utils::open_direct_handle_data(info.index(0).deref().cast()),
        c"Argument 0".p(),
        receiver.address_type(),
    );
    if !maybe_delta_pages.to_bool() {
        return;
    }
    let delta_pages = *maybe_delta_pages.deref_mut();
    rt::scoped!(CppGCManagedPtr<BackingStore>, backing_store = receiver.backing_store());
    let old_pages = backing_store.arrow_mut().byte_length(MEMORY_ORDER_SEQ_CST) / WASM_PAGE_SIZE;
    let max_pages = receiver.maximum_pages() as usize;
    if delta_pages > max_pages.wrapping_sub(old_pages) {
        thrower.range_error(c"Maximum memory size exceeded".p(), rt::va!());
        return;
    }
    let ret_: i32 = if delta_pages > V8_MAX_WASM_MEMORY64_PAGES.wrapping_sub(old_pages) {
        -1
    } else {
        const { assert!(V8_MAX_WASM_MEMORY64_PAGES <= MAX_UINT32 as usize) };
        WasmMemoryObject::grow(isolate, receiver, delta_pages as u32, GrowMode::GrowBy)
    };
    if ret_ == -1 {
        thrower.range_error(c"Unable to grow instance memory".p(), rt::va!());
        return;
    }
    Ptr::to(&mut info.get_return_value()).set_local(Utils::to_local_object(address_value_from_unsigned(
        isolate,
        receiver.address_type(),
        ret_ as u32,
    )));
}

/// WebAssembly.Memory.buffer -> ArrayBuffer
pub unsafe fn web_assembly_memory_get_buffer_impl(info: Ptr<FunctionCallbackInfo<Value>>) {
    rt::object!(js_api_scope = WasmJSApiScope::construct(info, c"WebAssembly.Memory.buffer".p()));
    let pair { first: isolate, second: thrower } = js_api_scope.isolate_and_thrower();
    let this_arg = DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_receiver(
        Utils::open_direct_handle_object(info.this_().deref()),
    );
    if !is_wasm_memory_object(this_arg.deref_object()) {
        thrower.type_error(c"Receiver is not a %s".p(), rt::va!(*NAME_WASM_MEMORY_OBJECT.p()));
        return;
    }
    let receiver = cast::<WasmMemoryObject, Object, _, DirectHandle<WasmMemoryObject>>(this_arg);
    let buffer = WasmMemoryObject::get_array_buffer(isolate, receiver);
    Ptr::to(&mut info.get_return_value()).set_local(Utils::to_local_js_array_buffer(buffer));
}

/// WebAssembly.Memory.toFixedLengthBuffer() -> ArrayBuffer
pub unsafe fn web_assembly_memory_to_fixed_length_buffer_impl(info: Ptr<FunctionCallbackInfo<Value>>) {
    rt::object!(js_api_scope = WasmJSApiScope::construct(info, c"WebAssembly.Memory.toFixedLengthBuffer()".p()));
    let pair { first: isolate, second: thrower } = js_api_scope.isolate_and_thrower();
    let this_arg = DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_receiver(
        Utils::open_direct_handle_object(info.this_().deref()),
    );
    if !is_wasm_memory_object(this_arg.deref_object()) {
        thrower.type_error(c"Receiver is not a %s".p(), rt::va!(*NAME_WASM_MEMORY_OBJECT.p()));
        return;
    }
    let receiver = cast::<WasmMemoryObject, Object, _, DirectHandle<WasmMemoryObject>>(this_arg);
    let buffer = WasmMemoryObject::change_array_buffer_resizability(isolate, receiver, ResizableFlag::new(false));
    Ptr::to(&mut info.get_return_value()).set_local(Utils::to_local_js_array_buffer(buffer));
}

/// WebAssembly.Memory.toResizableBuffer() -> ArrayBuffer
pub unsafe fn web_assembly_memory_to_resizable_buffer_impl(info: Ptr<FunctionCallbackInfo<Value>>) {
    rt::object!(js_api_scope = WasmJSApiScope::construct(info, c"WebAssembly.Memory.toResizableBuffer()".p()));
    let pair { first: isolate, second: thrower } = js_api_scope.isolate_and_thrower();
    let this_arg = DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_receiver(
        Utils::open_direct_handle_object(info.this_().deref()),
    );
    if !is_wasm_memory_object(this_arg.deref_object()) {
        thrower.type_error(c"Receiver is not a %s".p(), rt::va!(*NAME_WASM_MEMORY_OBJECT.p()));
        return;
    }
    let receiver = cast::<WasmMemoryObject, Object, _, DirectHandle<WasmMemoryObject>>(this_arg);
    if !receiver.has_maximum_pages() {
        thrower.type_error(c"Memory must have a maximum".p(), rt::va!());
        return;
    }
    let buffer = WasmMemoryObject::change_array_buffer_resizability(isolate, receiver, ResizableFlag::new(true));
    Ptr::to(&mut info.get_return_value()).set_local(Utils::to_local_js_array_buffer(buffer));
}

pub unsafe fn web_assembly_exception_get_arg_impl(info: Ptr<FunctionCallbackInfo<Value>>) {
    rt::object!(js_api_scope = WasmJSApiScope::construct(info, c"WebAssembly.Exception.getArg()".p()));
    let pair { first: isolate, second: thrower } = js_api_scope.isolate_and_thrower();
    let this_arg = DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_receiver(
        Utils::open_direct_handle_object(info.this_().deref()),
    );
    if !is_wasm_exception_package(this_arg.deref_object()) {
        thrower.type_error(c"Receiver is not a %s".p(), rt::va!(*NAME_WASM_EXCEPTION_PACKAGE.p()));
        return;
    }
    let exception = cast::<WasmExceptionPackage, Object, _, DirectHandle<WasmExceptionPackage>>(this_arg);
    let mut tag_object = <DirectHandle<WasmTagObject>>::new();
    if !get_first_argument_as_tag(info, thrower).to_handle(tag_object.p()) {
        return;
    }
    let maybe_index =
        enforce_uint32(c"Index".p(), Utils::open_direct_handle_data(info.index(1).deref().cast()), isolate, thrower);
    if !maybe_index.to_bool() {
        return;
    }
    let index = *maybe_index.deref_mut();
    let maybe_values = WasmExceptionPackage::get_exception_values(isolate, exception);
    let this_tag = WasmExceptionPackage::get_exception_tag(isolate, exception);
    rt::dcheck!(is_wasm_exception_tag(this_tag.deref_object()));
    if tag_object.tag().base.ne(this_tag.deref_object().base) {
        thrower.type_error(c"First argument does not match the exception tag".p(), rt::va!());
        return;
    }
    let sig = get_type_canonicalizer().lookup_function_signature(CanonicalTypeIndex {
        base: TypeIndex { index: tag_object.canonical_type_index() as u32 },
    });
    rt::dcheck!(!is_undefined_object(maybe_values.deref_object()));
    let values = cast::<fixed_array::FixedArray, Object, _, DirectHandle<fixed_array::FixedArray>>(maybe_values);
    if index >= sig.parameter_count() as u32 {
        thrower.range_error(c"Index out of range".p(), rt::va!());
        return;
    }
    // First, find the index in the values array.
    let mut decode_index: u32 = 0;
    // Since the bounds check above passed, the cast to int is safe.
    for i in 0..index as i32 {
        match sig.get_param(i as usize).kind() {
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
    let mut return_value = info.get_return_value();
    match sig.get_param(index as usize).kind() {
        ValueKind::I32 => {
            let mut u32_bits: u32 = 0;
            decode_i32_exception_value(values, decode_index.p(), u32_bits.p());
            return_value.set_i32(u32_bits as i32);
        }
        ValueKind::I64 => {
            let mut u64_bits: usize = 0;
            decode_i64_exception_value(values, decode_index.p(), u64_bits.p());
            return_value.set_local(Utils::to_local::<BigInt, _, v8_primitive::BigInt>(BigInt::from_int64_isolate(
                isolate,
                u64_bits as isize,
                AllocationType::Young,
            )));
        }
        ValueKind::F32 => {
            let mut f32_bits: u32 = 0;
            decode_i32_exception_value(values, decode_index.p(), f32_bits.p());
            return_value.set_f64(bit_cast::<f32, _>(f32_bits.p()) as f64);
        }
        ValueKind::F64 => {
            let mut f64_bits: usize = 0;
            decode_i64_exception_value(values, decode_index.p(), f64_bits.p());
            return_value.set_f64(bit_cast::<f64, _>(f64_bits.p()));
        }
        ValueKind::Ref | ValueKind::RefNull => {
            let obj = DirectHandle::<Object, Handle<Object>>::with_object_object(values.get(decode_index), isolate);
            if !wasm_object_to_js_return_value(
                return_value.p(),
                obj,
                sig.get_param(index as usize).base,
                isolate,
                thrower,
            ) {
                return;
            }
        }
        ValueKind::S128 => {
            thrower.type_error(c"Invalid type v128".p(), rt::va!());
        }
        ValueKind::I8 | ValueKind::I16 | ValueKind::F16 | ValueKind::Void | ValueKind::Top | ValueKind::Bottom => {
            unreachable!();
        }
    }
}

pub unsafe fn web_assembly_exception_is_impl(info: Ptr<FunctionCallbackInfo<Value>>) {
    rt::object!(js_api_scope = WasmJSApiScope::construct(info, c"WebAssembly.Exception.is()".p()));
    let pair { first: isolate, second: thrower } = js_api_scope.isolate_and_thrower();
    let this_arg = DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_receiver(
        Utils::open_direct_handle_object(info.this_().deref()),
    );
    if !is_wasm_exception_package(this_arg.deref_object()) {
        thrower.type_error(c"Receiver is not a %s".p(), rt::va!(*NAME_WASM_EXCEPTION_PACKAGE.p()));
        return;
    }
    let exception = cast::<WasmExceptionPackage, Object, _, DirectHandle<WasmExceptionPackage>>(this_arg);
    let tag = WasmExceptionPackage::get_exception_tag(isolate, exception);
    rt::dcheck!(is_wasm_exception_tag(tag.deref_object()));
    let mut tag_object = <DirectHandle<WasmTagObject>>::new();
    if !get_first_argument_as_tag(info, thrower).to_handle(tag_object.p()) {
        return;
    }
    Ptr::to(&mut info.get_return_value()).set_bool(tag_object.tag().base.eq(tag.deref_object().base));
}

pub unsafe fn web_assembly_exception_get_stack_impl(info: Ptr<FunctionCallbackInfo<Value>>) {
    rt::object!(js_api_scope = WasmJSApiScope::construct(info, c"WebAssembly.Exception.stack()".p()));
    let thrower = js_api_scope.thrower();
    let this_arg = DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_receiver(
        Utils::open_direct_handle_object(info.this_().deref()),
    );
    if !is_wasm_exception_package(this_arg.deref_object()) {
        thrower.type_error(c"Receiver is not a %s".p(), rt::va!(*NAME_WASM_EXCEPTION_PACKAGE.p()));
        return;
    }
    let exception = cast::<WasmExceptionPackage, Object, _, DirectHandle<WasmExceptionPackage>>(this_arg);
    Ptr::to(&mut info.get_return_value()).set_undefined();
}

pub unsafe fn web_assembly_global_get_value_common(js_api_scope: Ptr<WasmJSApiScope>) {
    let pair { first: isolate, second: thrower } = js_api_scope.isolate_and_thrower();
    let info = js_api_scope.callback_info(); // Needed by EXTRACT_THIS.
    let this_arg = DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_receiver(
        Utils::open_direct_handle_object(info.this_().deref()),
    );
    if !is_wasm_global_object(this_arg.deref_object()) {
        thrower.type_error(c"Receiver is not a %s".p(), rt::va!(*NAME_WASM_GLOBAL_OBJECT.p()));
        return;
    }
    let receiver = cast::<WasmGlobalObject, Object, _, DirectHandle<WasmGlobalObject>>(this_arg);
    let mut return_value = info.get_return_value();
    let receiver_type = receiver.unsafe_type();
    match receiver_type.kind() {
        ValueKind::I32 => {
            return_value.set_i32(receiver.get_i32());
        }
        ValueKind::I64 => {
            return_value.set_local(Utils::to_local::<BigInt, _, v8_primitive::BigInt>(BigInt::from_int64_isolate(
                isolate,
                receiver.get_i64(),
                AllocationType::Young,
            )));
        }
        ValueKind::F32 => {
            return_value.set_f64(receiver.get_f32() as f64);
        }
        ValueKind::F64 => {
            return_value.set_f64(receiver.get_f64());
        }
        ValueKind::S128 => {
            thrower.type_error(c"Can't get the value of s128 WebAssembly.Global".p(), rt::va!());
        }
        ValueKind::Ref | ValueKind::RefNull => {
            if !wasm_object_to_js_return_value(
                return_value.p(),
                receiver.get_ref(),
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
pub unsafe fn web_assembly_global_value_of_impl(info: Ptr<FunctionCallbackInfo<Value>>) {
    rt::object!(js_api_scope = WasmJSApiScope::construct(info, c"WebAssembly.Global.valueOf()".p()));
    web_assembly_global_get_value_common(js_api_scope);
}

/// get WebAssembly.Global.value -> num
pub unsafe fn web_assembly_global_get_value_impl(info: Ptr<FunctionCallbackInfo<Value>>) {
    rt::object!(js_api_scope = WasmJSApiScope::construct(info, c"get WebAssembly.Global.value)".p()));
    web_assembly_global_get_value_common(js_api_scope);
}

/// set WebAssembly.Global.value(num)
pub unsafe fn web_assembly_global_set_value_impl(info: Ptr<FunctionCallbackInfo<Value>>) {
    rt::object!(js_api_scope = WasmJSApiScope::construct(info, c"set WebAssembly.Global.value)".p()));
    let pair { first: isolate, second: thrower } = js_api_scope.isolate_and_thrower();
    let this_arg = DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_receiver(
        Utils::open_direct_handle_object(info.this_().deref()),
    );
    if !is_wasm_global_object(this_arg.deref_object()) {
        thrower.type_error(c"Receiver is not a %s".p(), rt::va!(*NAME_WASM_GLOBAL_OBJECT.p()));
        return;
    }
    let receiver = cast::<WasmGlobalObject, Object, _, DirectHandle<WasmGlobalObject>>(this_arg);
    if receiver.is_mutable() == 0 {
        thrower.type_error(c"Can't set the value of an immutable global.".p(), rt::va!());
        return;
    }
    let mut value = Utils::open_direct_handle_data(info.index(0).deref().cast());
    let unsafe_type = receiver.unsafe_type();
    match unsafe_type.kind() {
        ValueKind::I32 => {
            let mut int32_value = DirectHandle::<Object, Handle<Object>>::new();
            if !Object::to_int32_direct_handle(isolate, value).to_handle_number(int32_value.p()) {
                return;
            }
            receiver.set_i32(number_to_int32(int32_value.deref_object()));
        }
        ValueKind::I64 => {
            let mut bigint_value = <DirectHandle<BigInt>>::new();
            if !BigInt::from_object_direct_handle(isolate, value).to_handle(bigint_value.p()) {
                return;
            }
            receiver.set_i64(bigint_value.as_int64(Ptr::null()));
        }
        ValueKind::F32 => {
            let mut number_value = DirectHandle::<Number, Handle<Number>>::new();
            if !Object::to_number_object_direct_handle(isolate, value).to_handle_direct_handle_ptr(number_value.p()) {
                return;
            }
            receiver.set_f32(double_to_float32(Object::number_value(number_value.deref())));
        }
        ValueKind::F64 => {
            let mut number_value = DirectHandle::<Number, Handle<Number>>::new();
            if !Object::to_number_object_direct_handle(isolate, value).to_handle_direct_handle_ptr(number_value.p()) {
                return;
            }
            receiver.set_f64(Object::number_value(number_value.deref()));
        }
        ValueKind::S128 => {
            thrower.type_error(c"Can't set the value of s128 WebAssembly.Global".p(), rt::va!());
        }
        ValueKind::Ref | ValueKind::RefNull => {
            let module: Ptr<WasmModule> = if receiver.has_trusted_data() {
                receiver.trusted_data(IsolateForSandbox::from_isolate(isolate)).module()
            } else {
                Ptr::null()
            };
            let mut error_message = Ptr::<i8>::null();
            if !js_to_wasm_object_wasm_module(isolate, module, value, unsafe_type, error_message.p())
                .to_handle_direct_handle_ptr(value.p())
            {
                thrower.type_error(c"%s".p(), rt::va!(error_message));
                return;
            }
            receiver.set_ref(value);
        }
        ValueKind::I8 | ValueKind::I16 | ValueKind::F16 | ValueKind::Top | ValueKind::Bottom | ValueKind::Void => {
            unreachable!();
        }
    }
}

pub unsafe fn web_assembly_compile(info: Ptr<FunctionCallbackInfo<Value>>) { web_assembly_compile_impl(info); }

pub unsafe fn web_assembly_exception_get_arg(info: Ptr<FunctionCallbackInfo<Value>>) {
    web_assembly_exception_get_arg_impl(info);
}

pub unsafe fn web_assembly_exception_get_stack(info: Ptr<FunctionCallbackInfo<Value>>) {
    web_assembly_exception_get_stack_impl(info);
}

pub unsafe fn web_assembly_exception_is(info: Ptr<FunctionCallbackInfo<Value>>) {
    web_assembly_exception_is_impl(info);
}

pub unsafe fn web_assembly_global_get_value(info: Ptr<FunctionCallbackInfo<Value>>) {
    web_assembly_global_get_value_impl(info);
}

pub unsafe fn web_assembly_global_set_value(info: Ptr<FunctionCallbackInfo<Value>>) {
    web_assembly_global_set_value_impl(info);
}

pub unsafe fn web_assembly_global_value_of(info: Ptr<FunctionCallbackInfo<Value>>) {
    web_assembly_global_value_of_impl(info);
}

pub unsafe fn web_assembly_instance_get_exports(info: Ptr<FunctionCallbackInfo<Value>>) {
    web_assembly_instance_get_exports_impl(info);
}

pub unsafe fn web_assembly_instantiate(info: Ptr<FunctionCallbackInfo<Value>>) { web_assembly_instantiate_impl(info); }

pub unsafe fn web_assembly_memory_get_buffer(info: Ptr<FunctionCallbackInfo<Value>>) {
    web_assembly_memory_get_buffer_impl(info);
}

pub unsafe fn web_assembly_memory_grow(info: Ptr<FunctionCallbackInfo<Value>>) { web_assembly_memory_grow_impl(info); }

pub unsafe fn web_assembly_memory_map_descriptor(info: Ptr<FunctionCallbackInfo<Value>>) {
    web_assembly_memory_map_descriptor_impl(info);
}

pub unsafe fn web_assembly_memory_map_descriptor_map(info: Ptr<FunctionCallbackInfo<Value>>) {
    web_assembly_memory_map_descriptor_map_impl(info);
}

pub unsafe fn web_assembly_memory_map_descriptor_unmap(info: Ptr<FunctionCallbackInfo<Value>>) {
    web_assembly_memory_map_descriptor_unmap_impl(info);
}

pub unsafe fn web_assembly_memory_to_fixed_length_buffer(info: Ptr<FunctionCallbackInfo<Value>>) {
    web_assembly_memory_to_fixed_length_buffer_impl(info);
}

pub unsafe fn web_assembly_memory_to_resizable_buffer(info: Ptr<FunctionCallbackInfo<Value>>) {
    web_assembly_memory_to_resizable_buffer_impl(info);
}

pub unsafe fn web_assembly_module_custom_sections(info: Ptr<FunctionCallbackInfo<Value>>) {
    web_assembly_module_custom_sections_impl(info);
}

pub unsafe fn web_assembly_module_exports(info: Ptr<FunctionCallbackInfo<Value>>) {
    web_assembly_module_exports_impl(info);
}

pub unsafe fn web_assembly_module_imports(info: Ptr<FunctionCallbackInfo<Value>>) {
    web_assembly_module_imports_impl(info);
}

pub unsafe fn web_assembly_table_get(info: Ptr<FunctionCallbackInfo<Value>>) { web_assembly_table_get_impl(info); }

pub unsafe fn web_assembly_table_get_length(info: Ptr<FunctionCallbackInfo<Value>>) {
    web_assembly_table_get_length_impl(info);
}

pub unsafe fn web_assembly_table_grow(info: Ptr<FunctionCallbackInfo<Value>>) { web_assembly_table_grow_impl(info); }

pub unsafe fn web_assembly_table_set(info: Ptr<FunctionCallbackInfo<Value>>) { web_assembly_table_set_impl(info); }

pub unsafe fn web_assembly_validate(info: Ptr<FunctionCallbackInfo<Value>>) { web_assembly_validate_impl(info); }

#[cfg(not(feature = "libv8.so"))]
/// TODO(titzer): we use the API to create the function template because the
/// internal guts are too ugly to replicate here.
pub unsafe fn new_function_template(
    isolate: Ptr<Isolate>,
    func: Option<unsafe fn(*const FunctionCallbackInfo<Value>)>,
    side_effect_type: SideEffectType,
) -> DirectHandle<FunctionTemplateInfo> {
    let v8_isolate = isolate.cast::<v8_isolate::Isolate>();
    let templ = FunctionTemplate::make(
        v8_isolate,
        func,
        Local::new(),
        Local::new(),
        0,
        ConstructorBehavior::Throw,
        side_effect_type,
        Ptr::null(),
        0,
        0,
        0,
    );
    Utils::open_direct_handle_function_template(templ.deref())
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn create_func(
    isolate: Ptr<Isolate>,
    name: DirectHandle<String>,
    func: Option<unsafe fn(*const FunctionCallbackInfo<Value>)>,
    side_effect_type: SideEffectType,
) -> DirectHandle<JSFunction> {
    let temp = new_function_template(isolate, func, side_effect_type);
    let function = <DirectHandle<JSFunction>>::from_handle(
        ApiNatives::instantiate_function(isolate, temp, MaybeDirectHandle::from_direct_handle_string(name))
            .to_handle_checked(),
    );
    // DCHECK(function->shared()->has_shared_name());
    function
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn install_func(
    isolate: Ptr<Isolate>,
    object: DirectHandle<JSObject>,
    str_: Ptr<i8>,
    func: Option<unsafe fn(*const FunctionCallbackInfo<Value>)>,
    length: i32,
    side_effect_type: SideEffectType,
) {
    let name = v8_str(isolate, str_);
    let function = create_func(isolate, name, func, side_effect_type);
    function.shared().set_length(length as u16);
    check!(
        !JSObject::has_real_named_property(isolate, object, DirectHandle::from_direct_handle(name))
            .from_maybe(Ptr::to(&mut true)),
        c"!JSObject::HasRealNamedProperty(isolate, object, name).FromMaybe(true)"
    );
    check!(object.map().is_extensible(), c"object->map()->is_extensible()");
    JSObject::add_property(
        isolate,
        object,
        DirectHandle::from_direct_handle(name),
        DirectHandle::from_direct_handle_js_function(function),
        NONE,
    );
}

pub unsafe fn create_constructor_func(
    isolate: Ptr<Isolate>,
    name: DirectHandle<String>,
    builtin: Builtin,
    length: i32,
) -> DirectHandle<JSFunction> {
    let sfi = <DirectHandle<SharedFunctionInfo>>::from_handle(isolate.factory().new_shared_function_info_for_builtin(
        MaybeDirectHandle::from_direct_handle(name),
        builtin,
        length,
        DONT_ADAPT,
        FunctionKind::NormalFunction,
    ));
    sfi.set_language_mode(LanguageMode::Strict);
    sfi.set_native(true);
    // WebIDL interface constructors have a read-only `prototype` property;
    // JSFunction::get_derived_map also relies on this when falling back to the
    // intrinsic default prototype.
    let function: DirectHandle<JSFunction> = {
        rt::local!(
            t = JSFunctionBuilder::construct(
                isolate,
                sfi,
                <DirectHandle<contexts::Context>>::from_handle_native_context(isolate.native_context())
            )
        );
        <DirectHandle<JSFunction>>::from_handle(
            t.set_map(DirectHandle::from_handle(isolate.function_with_readonly_prototype_map())).build(),
        )
    };
    function
}

pub unsafe fn install_constructor_func(
    isolate: Ptr<Isolate>,
    object: DirectHandle<JSObject>,
    str_: Ptr<i8>,
    builtin: Builtin,
    length: i32,
) -> DirectHandle<JSFunction> {
    let name = v8_str(isolate, str_);
    let function = create_constructor_func(isolate, name, builtin, length);
    check!(
        !JSObject::has_real_named_property(isolate, object, DirectHandle::from_direct_handle(name))
            .from_maybe(Ptr::to(&mut true)),
        c"!JSObject::HasRealNamedProperty(isolate, object, name).FromMaybe(true)"
    );
    check!(object.map().is_extensible(), c"object->map()->is_extensible()");
    JSObject::add_property(
        isolate,
        object,
        DirectHandle::from_direct_handle(name),
        DirectHandle::from_direct_handle_js_function(function),
        DONT_ENUM,
    );
    function
}

pub unsafe fn getter_name(isolate: Ptr<Isolate>, name: DirectHandle<String>) -> DirectHandle<String> {
    Name::to_function_name_with_prefix(
        isolate,
        DirectHandle::from_direct_handle(name),
        DirectHandle::from_handle_internalized_string(isolate.factory().get_string()),
    )
    .to_handle_checked()
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn install_getter(
    isolate: Ptr<Isolate>,
    object: DirectHandle<JSObject>,
    str_: Ptr<i8>,
    func: Option<unsafe fn(*const FunctionCallbackInfo<Value>)>,
) {
    let name = v8_str(isolate, str_);
    let function = create_func(isolate, getter_name(isolate, name), func, SideEffectType::HasNoSideEffect);
    JSObject::define_own_accessor_ignore_attributes_js_object(
        object,
        DirectHandle::from_direct_handle(name),
        DirectHandle::from_direct_handle_js_function(function),
        DirectHandle::from_handle_null(isolate.factory().null_value()),
        NONE,
    )
    .check();
}

pub unsafe fn setter_name(isolate: Ptr<Isolate>, name: DirectHandle<String>) -> DirectHandle<String> {
    Name::to_function_name_with_prefix(
        isolate,
        DirectHandle::from_direct_handle(name),
        DirectHandle::from_handle_internalized_string(isolate.factory().set_string_2()),
    )
    .to_handle_checked()
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn install_getter_setter(
    isolate: Ptr<Isolate>,
    object: DirectHandle<JSObject>,
    str_: Ptr<i8>,
    getter: Option<unsafe fn(*const FunctionCallbackInfo<Value>)>,
    setter: Option<unsafe fn(*const FunctionCallbackInfo<Value>)>,
) {
    let name = v8_str(isolate, str_);
    let getter_func = create_func(isolate, getter_name(isolate, name), getter, SideEffectType::HasNoSideEffect);
    let setter_func = create_func(isolate, setter_name(isolate, name), setter, SideEffectType::HasSideEffect);
    setter_func.shared().set_length(1);
    JSObject::define_own_accessor_ignore_attributes_js_object(
        object,
        DirectHandle::from_direct_handle(name),
        DirectHandle::from_direct_handle_js_function(getter_func),
        DirectHandle::from_direct_handle_js_function(setter_func),
        NONE,
    )
    .check();
}

pub unsafe fn setup_constructor(
    isolate: Ptr<Isolate>,
    constructor: DirectHandle<JSFunction>,
    context_index: ContextField,
    instance_type: InstanceType,
    instance_size: i32,
    name: Ptr<i8>,
    in_object_properties: i32,
) -> DirectHandle<JSObject> {
    // Needed by fast_initialize_derived_map so subclass maps preserve in-object
    // fields (e.g. for WebAssembly.Exception).
    constructor.shared().set_expected_nof_properties(in_object_properties as u8);
    JSFunction::ensure_has_initial_map(isolate, constructor);
    let proto = <DirectHandle<JSObject>>::with_object(
        cast::<JSObject, JSReceiver, _, Tagged<JSObject>>(constructor.instance_prototype()),
        isolate,
    );
    let map = isolate.factory().new_contextful_map(
        DirectHandle::from_direct_handle_js_function(constructor),
        instance_type,
        instance_size,
        ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
        in_object_properties,
        AllocationType::Map,
    );
    JSFunction::set_initial_map(isolate, constructor, map, DirectHandle::from_direct_handle_js_object(proto));
    let ro_attributes = DONT_ENUM | READ_ONLY;
    JSObject::add_property(
        isolate,
        proto,
        DirectHandle::from_handle_symbol(isolate.factory().to_string_tag_symbol()),
        DirectHandle::from_direct_handle(v8_str(isolate, name)),
        ro_attributes,
    );
    // Record the native context index on the constructor so
    // JSFunction::get_derived_map can look up the realm's intrinsic default
    // prototype when `new.target.prototype` is not a JSReceiver.
    JSObject::add_property(
        isolate,
        DirectHandle::from_direct_handle_js_function(constructor),
        DirectHandle::from_handle_symbol(isolate.factory().native_context_index_symbol()),
        DirectHandle::from_direct_handle_smi(direct_handle_tagged(Smi::from_int(context_index as i32), isolate)),
        ro_attributes,
    );
    isolate.native_context().set_no_cell(
        context_index as i32,
        TaggedObject::from_tagged_impl(constructor.deref().base.base),
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    proto
}

pub static WASM_EXCEPTION_TAG_PARAMS: rt::Const<[ValueType; 1]> =
    rt::Const::new([ValueType { base: ValueTypeBase { bit_field: 6149 } }]);

pub static WASM_EXCEPTION_TAG_SIGNATURE: rt::Const<FunctionSig> =
    rt::Const::new(FunctionSig { return_count: 0, parameter_count: 1, reps: WASM_EXCEPTION_TAG_PARAMS.p().cast() });

#[cfg(not(feature = "libv8.so"))]
impl WasmJs {
    pub unsafe fn prepare_for_snapshot(isolate: Ptr<Isolate>) {
        let global = <DirectHandle<JSGlobalObject>>::from_handle(isolate.global_object());
        let native_context = <DirectHandle<NativeContext>>::with_object(global.native_context(), isolate);
        check!(
            is_undefined_object(native_context.get_no_cell(ContextField::WASM_WEBASSEMBLY_OBJECT_INDEX as i32)),
            c"IsUndefined( native_context->GetNoCell(Context::WASM_WEBASSEMBLY_OBJECT_INDEX))"
        );
        check!(
            is_undefined_object(native_context.get_no_cell(ContextField::WASM_MODULE_CONSTRUCTOR_INDEX as i32)),
            c"IsUndefined( native_context->GetNoCell(Context::WASM_MODULE_CONSTRUCTOR_INDEX))"
        );
        let f = isolate.factory();
        // Create the WebAssembly object.
        let web_assembly_string = v8_str(isolate, c"WebAssembly".p());
        // Not supposed to be called, hence using the Illegal builtin as code.
        let sfi = <DirectHandle<SharedFunctionInfo>>::from_handle(f.new_shared_function_info_for_builtin(
            MaybeDirectHandle::from_direct_handle(web_assembly_string),
            builtin::Illegal,
            0,
            DONT_ADAPT,
            FunctionKind::NormalFunction,
        ));
        sfi.set_language_mode(LanguageMode::Strict);
        let ctor: DirectHandle<JSFunction> = {
            rt::local!(
                t = JSFunctionBuilder::construct(
                    isolate,
                    sfi,
                    DirectHandle::from_direct_handle_native_context(native_context)
                )
            );
            <DirectHandle<JSFunction>>::from_handle(t.build())
        };
        JSFunction::set_prototype(
            isolate,
            ctor,
            DirectHandle::from_handle_js_object(isolate.initial_object_prototype()),
        );
        let webassembly = <DirectHandle<JSObject>>::from_handle(f.new_js_object(
            ctor,
            AllocationType::Old,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        native_context.set_wasm_webassembly_object(webassembly.deref());
        JSObject::add_property(
            isolate,
            webassembly,
            DirectHandle::from_handle_symbol(f.to_string_tag_symbol()),
            DirectHandle::from_direct_handle(web_assembly_string),
            RO_ATTRIBUTES,
        );
        install_func(
            isolate,
            webassembly,
            c"compile".p(),
            Some(web_assembly_compile_plain),
            1,
            SideEffectType::HasSideEffect,
        );
        install_func(
            isolate,
            webassembly,
            c"validate".p(),
            Some(web_assembly_validate_plain),
            1,
            SideEffectType::HasSideEffect,
        );
        install_func(
            isolate,
            webassembly,
            c"instantiate".p(),
            Some(web_assembly_instantiate_plain),
            1,
            SideEffectType::HasSideEffect,
        );
        // Create the Module object.
        Self::install_module(isolate, webassembly);
        // Create the Instance object.
        let instance_constructor =
            install_constructor_func(isolate, webassembly, c"Instance".p(), builtin::WebAssemblyInstance, 1);
        let instance_proto = setup_constructor(
            isolate,
            instance_constructor,
            ContextField::WASM_INSTANCE_CONSTRUCTOR_INDEX,
            instance_types::WASM_INSTANCE_OBJECT_TYPE,
            WasmInstanceObject::HEADER_SIZE,
            c"WebAssembly.Instance".p(),
            0,
        );
        install_getter(isolate, instance_proto, c"exports".p(), Some(web_assembly_instance_get_exports_plain));
        // Create the Table object.
        let table_constructor =
            install_constructor_func(isolate, webassembly, c"Table".p(), builtin::WebAssemblyTable, 1);
        let table_proto = setup_constructor(
            isolate,
            table_constructor,
            ContextField::WASM_TABLE_CONSTRUCTOR_INDEX,
            instance_types::WASM_TABLE_OBJECT_TYPE,
            WasmTableObject::HEADER_SIZE,
            c"WebAssembly.Table".p(),
            0,
        );
        install_getter(isolate, table_proto, c"length".p(), Some(web_assembly_table_get_length_plain));
        install_func(
            isolate,
            table_proto,
            c"grow".p(),
            Some(web_assembly_table_grow_plain),
            1,
            SideEffectType::HasSideEffect,
        );
        install_func(
            isolate,
            table_proto,
            c"set".p(),
            Some(web_assembly_table_set_plain),
            1,
            SideEffectType::HasSideEffect,
        );
        install_func(
            isolate,
            table_proto,
            c"get".p(),
            Some(web_assembly_table_get_plain),
            1,
            SideEffectType::HasNoSideEffect,
        );
        // Create the Memory object.
        let memory_constructor =
            install_constructor_func(isolate, webassembly, c"Memory".p(), builtin::WebAssemblyMemory, 1);
        let memory_proto = setup_constructor(
            isolate,
            memory_constructor,
            ContextField::WASM_MEMORY_CONSTRUCTOR_INDEX,
            instance_types::WASM_MEMORY_OBJECT_TYPE,
            WasmMemoryObject::HEADER_SIZE,
            c"WebAssembly.Memory".p(),
            0,
        );
        install_func(
            isolate,
            memory_proto,
            c"grow".p(),
            Some(web_assembly_memory_grow_plain),
            1,
            SideEffectType::HasSideEffect,
        );
        install_getter(isolate, memory_proto, c"buffer".p(), Some(web_assembly_memory_get_buffer_plain));
        install_func(
            isolate,
            memory_proto,
            c"toFixedLengthBuffer".p(),
            Some(web_assembly_memory_to_fixed_length_buffer_plain),
            0,
            SideEffectType::HasSideEffect,
        );
        install_func(
            isolate,
            memory_proto,
            c"toResizableBuffer".p(),
            Some(web_assembly_memory_to_resizable_buffer_plain),
            0,
            SideEffectType::HasSideEffect,
        );
        // Create the Global object.
        let global_constructor =
            install_constructor_func(isolate, webassembly, c"Global".p(), builtin::WebAssemblyGlobal, 1);
        let global_proto = setup_constructor(
            isolate,
            global_constructor,
            ContextField::WASM_GLOBAL_CONSTRUCTOR_INDEX,
            instance_types::WASM_GLOBAL_OBJECT_TYPE,
            WasmGlobalObject::HEADER_SIZE,
            c"WebAssembly.Global".p(),
            0,
        );
        install_func(
            isolate,
            global_proto,
            c"valueOf".p(),
            Some(web_assembly_global_value_of_plain),
            0,
            SideEffectType::HasNoSideEffect,
        );
        install_getter_setter(
            isolate,
            global_proto,
            c"value".p(),
            Some(web_assembly_global_get_value_plain),
            Some(web_assembly_global_set_value_plain),
        );
        // Create the Exception object.
        let tag_constructor = install_constructor_func(isolate, webassembly, c"Tag".p(), builtin::WebAssemblyTag, 1);
        setup_constructor(
            isolate,
            tag_constructor,
            ContextField::WASM_TAG_CONSTRUCTOR_INDEX,
            instance_types::WASM_TAG_OBJECT_TYPE,
            WasmTagObject::HEADER_SIZE,
            c"WebAssembly.Tag".p(),
            0,
        );
        let js_tag = WasmExceptionTag::make(isolate, 0);
        // Note the canonical_type_index is reset in WasmJs::install s.t.
        // type_canonicalizer bookkeeping remains valid.
        let js_tag_object = <DirectHandle<JSObject>>::from_direct_handle_wasm_tag_object(WasmTagObject::make(
            isolate,
            WASM_EXCEPTION_TAG_SIGNATURE.p(),
            INITIAL_CANONICAL_TYPE_INDEX,
            <DirectHandle<HeapObject>>::from_direct_handle_wasm_exception_tag(js_tag),
            DirectHandle::new(),
            MaybeDirectHandle::new(),
        ));
        native_context.set_wasm_js_tag(js_tag_object.deref());
        JSObject::add_property_str(
            isolate,
            webassembly,
            c"JSTag".p(),
            DirectHandle::from_direct_handle_js_object(js_tag_object),
            RO_ATTRIBUTES,
        );
        // Set up the runtime exception constructor.
        let exception_constructor =
            install_constructor_func(isolate, webassembly, c"Exception".p(), builtin::WebAssemblyException, 2);
        let exception_proto = setup_constructor(
            isolate,
            exception_constructor,
            ContextField::WASM_EXCEPTION_CONSTRUCTOR_INDEX,
            instance_types::WASM_EXCEPTION_PACKAGE_TYPE,
            WasmExceptionPackage::SIZE,
            c"WebAssembly.Exception".p(),
            WasmExceptionPackage::IN_OBJECT_FIELD_COUNT as i32,
        );
        install_func(
            isolate,
            exception_proto,
            c"getArg".p(),
            Some(web_assembly_exception_get_arg_plain),
            2,
            SideEffectType::HasSideEffect,
        );
        install_func(
            isolate,
            exception_proto,
            c"is".p(),
            Some(web_assembly_exception_is_plain),
            1,
            SideEffectType::HasSideEffect,
        );
        install_getter(isolate, exception_proto, c"stack".p(), Some(web_assembly_exception_get_stack_plain));
        let initial_map = <DirectHandle<Map>>::with_object(exception_constructor.initial_map(), isolate);
        Map::ensure_descriptor_slack(isolate, initial_map, 2);
        let mut d = Descriptor::data_field_isolate(
            isolate,
            DirectHandle::from_handle_symbol(f.wasm_exception_tag_symbol()),
            initial_map.get_in_object_property_offset(WasmExceptionPackage::TAG_INDEX as i32),
            DONT_ENUM,
            Representation::tagged(),
            true,
        );
        initial_map.append_descriptor(isolate, d.p());
        let mut d = Descriptor::data_field_isolate(
            isolate,
            DirectHandle::from_handle_symbol(f.wasm_exception_values_symbol()),
            initial_map.get_in_object_property_offset(WasmExceptionPackage::VALUES_INDEX as i32),
            DONT_ENUM,
            Representation::tagged(),
            true,
        );
        initial_map.append_descriptor(isolate, d.p());
        // By default, make all exported functions an instance of {Function}.
        let function_map = <DirectHandle<Map>>::from_handle(isolate.function_without_prototype_map());
        native_context.set_wasm_exported_function_map(function_map.deref());
        // Setup errors.
        install_error(
            isolate,
            webassembly,
            DirectHandle::from_handle_internalized_string(f.compile_error_string()),
            ContextField::WASM_COMPILE_ERROR_FUNCTION_INDEX as i32,
            builtin::ErrorConstructor,
            1,
        );
        install_error(
            isolate,
            webassembly,
            DirectHandle::from_handle_internalized_string(f.link_error_string()),
            ContextField::WASM_LINK_ERROR_FUNCTION_INDEX as i32,
            builtin::ErrorConstructor,
            1,
        );
        install_error(
            isolate,
            webassembly,
            DirectHandle::from_handle_internalized_string(f.runtime_error_string()),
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
    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn install_module(isolate: Ptr<Isolate>, webassembly: DirectHandle<JSObject>) {
        let global = <DirectHandle<JSGlobalObject>>::from_handle(isolate.global_object());
        let native_context = <DirectHandle<NativeContext>>::with_object(global.native_context(), isolate);
        let module_constructor: DirectHandle<JSFunction>;
        if V8_FLAGS.js_source_phase_imports.to_value() {
            // Check that this is a reinstallation of the Module object.
            let name = v8_str(isolate, c"Module".p());
            check!(
                JSObject::has_real_named_property(isolate, webassembly, DirectHandle::from_direct_handle(name))
                    .to_checked(),
                c"JSObject::HasRealNamedProperty(isolate, webassembly, name).ToChecked()"
            );
            // Reinstall the Module object with AbstractModuleSource as prototype.
            module_constructor = create_constructor_func(isolate, name, builtin::WebAssemblyModule, 1);
            // WebAssembly.Module is a subclass of %AbstractModuleSource%, hence
            // Object.GetPrototypeOf(WebAssembly.Module) === %AbstractModuleSource%.
            JSObject::force_set_prototype(
                isolate,
                DirectHandle::from_direct_handle_js_function(module_constructor),
                DirectHandle::from_direct_handle_js_function(direct_handle_tagged(
                    native_context.abstract_module_source_function(),
                    isolate,
                )),
            );
            JSObject::set_own_property_ignore_attributes(
                webassembly,
                DirectHandle::from_direct_handle(name),
                DirectHandle::from_direct_handle_js_function(module_constructor),
                DONT_ENUM,
            )
            .assert();
        } else {
            module_constructor =
                install_constructor_func(isolate, webassembly, c"Module".p(), builtin::WebAssemblyModule, 1);
        }
        let module_proto = setup_constructor(
            isolate,
            module_constructor,
            ContextField::WASM_MODULE_CONSTRUCTOR_INDEX,
            instance_types::WASM_MODULE_OBJECT_TYPE,
            WasmModuleObject::HEADER_SIZE,
            c"WebAssembly.Module".p(),
            0,
        );
        if V8_FLAGS.js_source_phase_imports.to_value() {
            // Object.getPrototypeOf(WebAssembly.Module.prototype) ===
            // %AbstractModuleSource.prototype%.
            JSObject::force_set_prototype(
                isolate,
                module_proto,
                DirectHandle::from_direct_handle_js_object(direct_handle_tagged(
                    native_context.abstract_module_source_prototype(),
                    isolate,
                )),
            );
        }
        install_func(
            isolate,
            DirectHandle::from_direct_handle_js_function(module_constructor),
            c"imports".p(),
            Some(web_assembly_module_imports_plain),
            1,
            SideEffectType::HasNoSideEffect,
        );
        install_func(
            isolate,
            DirectHandle::from_direct_handle_js_function(module_constructor),
            c"exports".p(),
            Some(web_assembly_module_exports_plain),
            1,
            SideEffectType::HasNoSideEffect,
        );
        install_func(
            isolate,
            DirectHandle::from_direct_handle_js_function(module_constructor),
            c"customSections".p(),
            Some(web_assembly_module_custom_sections_plain),
            2,
            SideEffectType::HasNoSideEffect,
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn install(isolate: Ptr<Isolate>) {
        let global = <DirectHandle<JSGlobalObject>>::from_handle(isolate.global_object());
        let native_context = <DirectHandle<NativeContext>>::with_object(global.native_context(), isolate);
        if native_context.is_wasm_js_installed().ne(Smi::zero().base) {
            return;
        }
        native_context.set_is_wasm_js_installed(Smi::from_int(1));
        // We always use the WebAssembly object from the native context; as this code
        // is executed before any user code, this is expected to be the same as the
        // global "WebAssembly" property. But even later during execution we always
        // want to use this preallocated object instead of whatever user code
        // installed as "WebAssembly" property.
        let webassembly = <DirectHandle<JSObject>>::with_object(native_context.wasm_webassembly_object(), isolate);
        if V8_FLAGS.js_source_phase_imports.to_value() {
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
        let expose_wasm = !V8_FLAGS.jitless.to_value()
            || V8_FLAGS.correctness_fuzzer_suppressions.to_value()
            || FlagValues::WASM_JITLESS.to_value();
        if expose_wasm {
            let web_assembly_string = v8_str(isolate, c"WebAssembly".p());
            JSObject::add_property(
                isolate,
                DirectHandle::from_direct_handle_js_global_object(global),
                DirectHandle::from_direct_handle(web_assembly_string),
                DirectHandle::from_direct_handle_js_object(webassembly),
                DONT_ENUM,
            );
        }
        // Reset the JSTag's canonical_type_index based on this Isolate's
        // type_canonicalizer.
        let js_tag_object = <DirectHandle<WasmTagObject>>::with_object(
            cast::<WasmTagObject, JSObject, _, Tagged<WasmTagObject>>(native_context.wasm_js_tag()),
            isolate,
        );
        js_tag_object.set_canonical_type_index(
            get_wasm_engine().type_canonicalizer().add_recursive_group(WASM_EXCEPTION_TAG_SIGNATURE.p()).index as i32,
        );
        if V8_FLAGS.wasm_test_streaming.to_value() {
            isolate.set_wasm_streaming_callback(Some(wasm_streaming_callback_for_testing_plain));
        }
        if isolate.wasm_streaming_callback().is_some() {
            install_func(
                isolate,
                webassembly,
                c"compileStreaming".p(),
                Some(web_assembly_compile_streaming_plain),
                1,
                SideEffectType::HasSideEffect,
            );
            install_func(
                isolate,
                webassembly,
                c"instantiateStreaming".p(),
                Some(web_assembly_instantiate_streaming_plain),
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
        if !FlagValues::WASM_JITLESS.to_value() {
            check!(
                native_context.is_wasm_jspi_installed().eq(Smi::zero().base),
                c"native_context->is_wasm_jspi_installed() == Smi::zero()"
            );
            isolate.wasm_init_jspi_feature();
            Self::install_js_promise_integration(isolate, webassembly);
            native_context.set_is_wasm_jspi_installed(Smi::from_int(1));
        }
    }

    pub unsafe fn install_conditional_features(isolate: Ptr<Isolate>, context: DirectHandle<NativeContext>) {
        let webassembly = <DirectHandle<JSObject>>::with_object(context.wasm_webassembly_object(), isolate);
        if !webassembly.map().is_extensible() {
            return;
        }
        if webassembly.map().is_access_check_needed() {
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
        if !FlagValues::WASM_JITLESS.to_value() {
            if context.is_wasm_jspi_installed().eq(Smi::zero().base) {
                isolate.wasm_init_jspi_feature();
                if Self::install_js_promise_integration(isolate, webassembly) {
                    context.set_is_wasm_jspi_installed(Smi::from_int(1));
                }
            }
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Return true if this call results in JSPI being installed.
    pub unsafe fn install_js_promise_integration(isolate: Ptr<Isolate>, webassembly: DirectHandle<JSObject>) -> bool {
        let suspender_string = v8_str(isolate, c"Suspender".p());
        if JSObject::has_real_named_property(isolate, webassembly, DirectHandle::from_direct_handle(suspender_string))
            .from_maybe(Ptr::to(&mut true))
        {
            return false;
        }
        let suspending_string = v8_str(isolate, c"Suspending".p());
        if JSObject::has_real_named_property(isolate, webassembly, DirectHandle::from_direct_handle(suspending_string))
            .from_maybe(Ptr::to(&mut true))
        {
            return false;
        }
        let promising_string = v8_str(isolate, c"promising".p());
        if JSObject::has_real_named_property(isolate, webassembly, DirectHandle::from_direct_handle(promising_string))
            .from_maybe(Ptr::to(&mut true))
        {
            return false;
        }
        let suspend_error_string = v8_str(isolate, c"SuspendError".p());
        if JSObject::has_real_named_property(
            isolate,
            webassembly,
            DirectHandle::from_direct_handle(suspend_error_string),
        )
        .from_maybe(Ptr::to(&mut true))
        {
            return false;
        }
        let suspending_constructor =
            install_constructor_func(isolate, webassembly, c"Suspending".p(), builtin::WebAssemblySuspending, 1);
        setup_constructor(
            isolate,
            suspending_constructor,
            ContextField::WASM_SUSPENDING_CONSTRUCTOR_INDEX,
            instance_types::WASM_SUSPENDING_OBJECT_TYPE,
            WasmSuspendingObject::HEADER_SIZE,
            c"WebAssembly.Suspending".p(),
            0,
        );
        install_func(
            isolate,
            webassembly,
            c"promising".p(),
            Some(web_assembly_promising_plain),
            1,
            SideEffectType::HasSideEffect,
        );
        install_error(
            isolate,
            webassembly,
            DirectHandle::from_handle_internalized_string(isolate.factory().suspend_error_string()),
            ContextField::WASM_SUSPEND_ERROR_FUNCTION_INDEX as i32,
            builtin::ErrorConstructor,
            1,
        );
        true
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn install_memory_control(
        isolate: Ptr<Isolate>,
        context: DirectHandle<NativeContext>,
        webassembly: DirectHandle<JSObject>,
    ) {
        // DCHECK(webassembly->map()->is_extensible());
        let v8_isolate = isolate.cast::<v8_isolate::Isolate>();
        let constructor_template = FunctionTemplate::make(
            v8_isolate,
            Some(web_assembly_memory_map_descriptor_plain),
            Local::new(),
            Local::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            Ptr::null(),
            0,
            0,
            0,
        );
        let templ = constructor_template.instance_template();
        let signature = Signature::make(v8_isolate, constructor_template);
        templ.set_isolate(
            v8_isolate,
            c"map".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                v8_isolate,
                Some(web_assembly_memory_map_descriptor_map_plain),
                Local::<Data>::from_local_value(Local::new()),
                signature,
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )),
            v8_object::NONE,
        );
        templ.set_isolate(
            v8_isolate,
            c"unmap".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                v8_isolate,
                Some(web_assembly_memory_map_descriptor_unmap_plain),
                Local::<Data>::from_local_value(Local::new()),
                signature,
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )),
            v8_object::NONE,
        );
        context
            .set_wasm_memory_map_descriptor_template(Utils::open_direct_handle_object_template(templ.deref()).deref());
        let constructor_info = Utils::open_direct_handle_function_template(constructor_template.deref());
        let name = v8_str(isolate, c"MemoryMapDescriptor".p());
        let constructor_handle = <DirectHandle<JSFunction>>::from_handle(
            ApiNatives::instantiate_function(
                isolate,
                constructor_info,
                MaybeDirectHandle::from_direct_handle_string(name),
            )
            .to_handle_checked(),
        );
        JSObject::add_property_str(
            isolate,
            webassembly,
            c"MemoryMapDescriptor".p(),
            DirectHandle::from_direct_handle_js_function(constructor_handle),
            DONT_ENUM,
        );
        context.set_wasm_memory_map_descriptor_constructor(constructor_handle.deref());
    }
}

pub unsafe fn compile_time_imports_from_options(
    ret: Ptr<CompileTimeImports>,
    options: Ptr<WasmModuleObjectCompileOptions>,
) {
    *ret.m() = CompileTimeImports::new();
    let _result = rt::guard(ret);
    if (options.builtins & CompileOptionsBuiltins::JS_STRING as i32) != 0 {
        (*ret).add(CompileTimeImport::JsString);
    }
    if !options.imported_string_constants_module.is_null() {
        ret.constants_module_mut().assign_str_2(options.imported_string_constants_module);
        (*ret).add(CompileTimeImport::StringConstants);
    }
    core::mem::forget(_result);
}

impl WasmJs {
    pub unsafe fn compile_time_imports_from_argument(
        ret: Ptr<CompileTimeImports>,
        arg: DirectHandle<Object, Handle<Object>>,
        isolate: Ptr<Isolate>,
        enabled_features: WasmEnabledFeatures,
    ) {
        rt::scoped!(CompileTimeImports, result = CompileTimeImports::new());
        if !is_js_receiver(arg.deref_object()) {
            ret.construct_move(result.p());
            return;
        }
        let receiver = cast::<JSReceiver, Object, _, DirectHandle<JSReceiver>>(arg);
        // ==================== Builtins ====================
        let mut builtins = DirectHandle::<JSAny, Handle<JSAny>>::new();
        if !cast::<JSAny, Object, _, MaybeHandle<JSAny>>(JSReceiver::get_property_str(
            isolate,
            receiver,
            c"builtins".p(),
        ))
        .to_direct_handle(builtins.p())
        {
            rt::dcheck!(isolate.has_exception());
            *ret.m() = CompileTimeImports::new();
            return;
        }
        if is_js_receiver(builtins.deref().base) {
            let mut length_obj = DirectHandle::<Object, Handle<Object>>::new();
            if !Object::get_length_from_array_like(isolate, cast::<JSReceiver, JSAny, _, _>(builtins))
                .to_direct_handle_ptr(length_obj.p())
            {
                rt::dcheck!(isolate.has_exception());
                *ret.m() = CompileTimeImports::new();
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
                    *ret.m() = CompileTimeImports::new();
                    return;
                }
                if !maybe_found.from_just() {
                    continue;
                }
                let mut value = DirectHandle::<Object, Handle<Object>>::new();
                if !Object::get_property(it, false).to_direct_handle(value.p()) {
                    rt::dcheck!(isolate.has_exception());
                    *ret.m() = CompileTimeImports::new();
                    return;
                }
                if is_string(value.deref_object()) {
                    let builtin = cast::<String, Object, _, Tagged<String>>(value.deref_object());
                    if builtin
                        .is_equal_to_string_view::<{ EqualityType::WholeString as i32 }>(string_view::of(c"js-string"))
                    {
                        result.add(CompileTimeImport::JsString);
                        continue;
                    }
                    if enabled_features.has_imported_strings_utf8() {
                        if builtin.is_equal_to_string_view::<{ EqualityType::WholeString as i32 }>(string_view::of(
                            c"text-encoder",
                        )) {
                            result.add(CompileTimeImport::TextEncoder);
                            continue;
                        }
                        if builtin.is_equal_to_string_view::<{ EqualityType::WholeString as i32 }>(string_view::of(
                            c"text-decoder",
                        )) {
                            result.add(CompileTimeImport::TextDecoder);
                            continue;
                        }
                    }
                    if enabled_features.has_custom_descriptors() && V8_FLAGS.wasm_js_interop.to_value() {
                        if builtin.is_equal_to_string_view::<{ EqualityType::WholeString as i32 }>(string_view::of(
                            c"js-prototypes",
                        )) {
                            result.add(CompileTimeImport::JsPrototypes);
                        }
                    }
                }
            }
        }
        // ==================== String constants ====================
        let imported_string_constants = <DirectHandle<String>>::from_handle(
            isolate.factory().internalize_utf8_string(string_view::of(c"importedStringConstants")),
        );
        if JSReceiver::has_property_isolate(
            isolate,
            receiver,
            DirectHandle::from_direct_handle(imported_string_constants),
        )
        .from_maybe(Ptr::to(&mut false))
        {
            let mut constants_value = DirectHandle::<Object, Handle<Object>>::new();
            if !JSReceiver::get_property(isolate, receiver, DirectHandle::from_direct_handle(imported_string_constants))
                .to_direct_handle(constants_value.p())
            {
                rt::dcheck!(isolate.has_exception());
                *ret.m() = CompileTimeImports::new();
                return;
            }
            if is_string(constants_value.deref_object()) {
                to_utf8_lossy(isolate, cast::<String, Object, _, _>(constants_value), result.constants_module_mut());
                result.add(CompileTimeImport::StringConstants);
            }
        }
        ret.construct_move(result.p());
    }
}

pub unsafe fn start_streaming_for_testing(
    isolate: Ptr<Isolate>,
    mut resolver: shared_ptr<CompilationResultResolver>,
) -> unique_ptr<WasmStreaming, default_delete<WasmStreaming>> {
    let _resolver = rt::guard(resolver.p());
    make_unique_with_args_wasm_streaming(Ptr::to(
        &mut rt::scoped(make_unique_with_args_wasm_streaming_impl_i8(
            isolate,
            Ptr::new(rt::literal(b"StartStreamingForTesting\0")),
            Ptr::to(&mut rt::scoped(CompileTimeImports::new()).0),
            resolver.p(),
        ))
        .0,
    ))
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/wasm/wasm_js.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
