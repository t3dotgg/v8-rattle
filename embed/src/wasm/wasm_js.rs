// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-js.cc, src/wasm/wasm-js.h
// What libv8.so has in another form than src/wasm/wasm_js.rs, or alone.

use super::*;
use crate::lib::functional::function_8_2;

pub unsafe extern "C" fn web_assembly_compile_c(p0: *const FunctionCallbackInfo<Value>) { web_assembly_compile(p0) }

pub unsafe extern "C" fn web_assembly_exception_get_arg_c(p0: *const FunctionCallbackInfo<Value>) {
    web_assembly_exception_get_arg(p0)
}

pub unsafe extern "C" fn web_assembly_exception_get_stack_c(p0: *const FunctionCallbackInfo<Value>) {
    web_assembly_exception_get_stack(p0)
}

pub unsafe extern "C" fn web_assembly_exception_is_c(p0: *const FunctionCallbackInfo<Value>) {
    web_assembly_exception_is(p0)
}

pub unsafe extern "C" fn web_assembly_global_get_value_c(p0: *const FunctionCallbackInfo<Value>) {
    web_assembly_global_get_value(p0)
}

pub unsafe extern "C" fn web_assembly_global_set_value_c(p0: *const FunctionCallbackInfo<Value>) {
    web_assembly_global_set_value(p0)
}

pub unsafe extern "C" fn web_assembly_global_value_of_c(p0: *const FunctionCallbackInfo<Value>) {
    web_assembly_global_value_of(p0)
}

pub unsafe extern "C" fn web_assembly_instance_get_exports_c(p0: *const FunctionCallbackInfo<Value>) {
    web_assembly_instance_get_exports(p0)
}

pub unsafe extern "C" fn web_assembly_instantiate_c(p0: *const FunctionCallbackInfo<Value>) {
    web_assembly_instantiate(p0)
}

pub unsafe extern "C" fn web_assembly_memory_get_buffer_c(p0: *const FunctionCallbackInfo<Value>) {
    web_assembly_memory_get_buffer(p0)
}

pub unsafe extern "C" fn web_assembly_memory_grow_c(p0: *const FunctionCallbackInfo<Value>) {
    web_assembly_memory_grow(p0)
}

pub unsafe extern "C" fn web_assembly_memory_map_descriptor_c(p0: *const FunctionCallbackInfo<Value>) {
    web_assembly_memory_map_descriptor(p0)
}

pub unsafe extern "C" fn web_assembly_memory_map_descriptor_map_c(p0: *const FunctionCallbackInfo<Value>) {
    web_assembly_memory_map_descriptor_map(p0)
}

pub unsafe extern "C" fn web_assembly_memory_map_descriptor_unmap_c(p0: *const FunctionCallbackInfo<Value>) {
    web_assembly_memory_map_descriptor_unmap(p0)
}

pub unsafe extern "C" fn web_assembly_memory_to_fixed_length_buffer_c(p0: *const FunctionCallbackInfo<Value>) {
    web_assembly_memory_to_fixed_length_buffer(p0)
}

pub unsafe extern "C" fn web_assembly_memory_to_resizable_buffer_c(p0: *const FunctionCallbackInfo<Value>) {
    web_assembly_memory_to_resizable_buffer(p0)
}

pub unsafe extern "C" fn web_assembly_module_custom_sections_c(p0: *const FunctionCallbackInfo<Value>) {
    web_assembly_module_custom_sections(p0)
}

pub unsafe extern "C" fn web_assembly_module_exports_c(p0: *const FunctionCallbackInfo<Value>) {
    web_assembly_module_exports(p0)
}

pub unsafe extern "C" fn web_assembly_module_imports_c(p0: *const FunctionCallbackInfo<Value>) {
    web_assembly_module_imports(p0)
}

pub unsafe extern "C" fn web_assembly_table_get_c(p0: *const FunctionCallbackInfo<Value>) { web_assembly_table_get(p0) }

pub unsafe extern "C" fn web_assembly_table_get_length_c(p0: *const FunctionCallbackInfo<Value>) {
    web_assembly_table_get_length(p0)
}

pub unsafe extern "C" fn web_assembly_table_grow_c(p0: *const FunctionCallbackInfo<Value>) {
    web_assembly_table_grow(p0)
}

pub unsafe extern "C" fn web_assembly_table_set_c(p0: *const FunctionCallbackInfo<Value>) { web_assembly_table_set(p0) }

pub unsafe extern "C" fn web_assembly_validate_c(p0: *const FunctionCallbackInfo<Value>) { web_assembly_validate(p0) }

impl WasmStreamingImpl {
    #[inline]
    pub unsafe fn finish(
        this: *mut Self,
        caching_callback: *const function_8_2<
            unsafe extern "C" fn(*const __policy_storage, *mut ModuleCachingInterface),
        >,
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
    pub unsafe fn set_more_functions_can_be_serialized_callback(
        this: *mut Self,
        callback: *mut function_8_2<unsafe extern "C" fn(*const __policy_storage, *mut CompiledWasmModule)>,
    ) {
        {
            rt::temp!(t, WasmStreamingImplSetMoreFunctionsCanBeSerializedCallbackClosure);
            rt::temp!(t_2, function<*const __policy_storage, *const shared_ptr<NativeModule>>);
            StreamingDecoder::set_more_functions_can_be_serialized_callback((*this).streaming_decoder.arrow(), {
                function::<*const __policy_storage, *const shared_ptr<NativeModule>>::construct_2::<
                    *mut WasmStreamingImplSetMoreFunctionsCanBeSerializedCallbackClosure,
                    WasmStreamingImplSetMoreFunctionsCanBeSerializedCallbackClosure,
                >(t_2.p(), {
                    *t.p() =
                        WasmStreamingImplSetMoreFunctionsCanBeSerializedCallbackClosure {
                            callback: function_8_2::<
                                unsafe extern "C" fn(*const __policy_storage, *mut CompiledWasmModule),
                            >::new_move(callback),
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
    pub callback: function_8_2<unsafe extern "C" fn(*const __policy_storage, *mut CompiledWasmModule)>,
    pub url: shared_ptr<string, *const string>,
}

impl WasmStreamingImplSetMoreFunctionsCanBeSerializedCallbackClosure {
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self {
            callback: function_8_2::<unsafe extern "C" fn(*const __policy_storage, *mut CompiledWasmModule)>::new_copy(
                &raw const (*other).callback,
            ),
            url: shared_ptr::<string, *const string>::new_copy((*other).url),
        }
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self {
            callback: function_8_2::<unsafe extern "C" fn(*const __policy_storage, *mut CompiledWasmModule)>::new_move(
                &raw mut (*other).callback,
            ),
            url: shared_ptr::<string, *const string>::new_move(&raw mut (*other).url),
        }
    }

    #[inline]
    pub unsafe fn call(this: *const Self, native_module: shared_ptr<NativeModule>) {
        {
            rt::temp!(t, string);
            rt::temp!(t_2, CompiledWasmModule);
            CompiledWasmModule::construct(t_2.p(), <shared_ptr<NativeModule>>::new_copy(native_module), {
                *t.p() = string::new_copy((*this).url.deref());
                t.live()
            });
            function_8_2::<unsafe extern "C" fn(*const __policy_storage, *mut CompiledWasmModule)>::call_2(
                &raw const (*this).callback,
                t_2.live(),
            );
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        shared_ptr::<string, *const string>::destroy(&raw mut (*this).url);
        function_8_2::<unsafe extern "C" fn(*const __policy_storage, *mut CompiledWasmModule)>::destroy(
            &raw mut (*this).callback,
        );
    }
}

pub unsafe fn wasm_streaming_construct_for_cxx(i0: usize, i1: usize) -> usize {
    WasmStreaming::construct(
        i0 as *mut WasmStreaming,
        rt::from_c_words::<unique_ptr<WasmStreamingImpl, default_delete<WasmStreamingImpl>>, 1>([i1]),
    );
    0
}

pub unsafe fn wasm_streaming_destroy_for_cxx(i0: usize) -> usize {
    WasmStreaming::destroy(i0 as *mut WasmStreaming);
    0
}

pub unsafe fn wasm_streaming_on_bytes_received_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    WasmStreaming::on_bytes_received(i0 as *mut WasmStreaming, i1 as *const u8, i2 as usize);
    0
}

pub unsafe fn wasm_streaming_finish_for_cxx(i0: usize, i1: usize) -> usize {
    WasmStreaming::finish(
        i0 as *mut WasmStreaming,
        i1 as *const function_8_2<unsafe extern "C" fn(*const __policy_storage, *mut ModuleCachingInterface)>,
    );
    0
}

impl WasmStreaming {
    /// {Finish} should be called after all received bytes where passed to
    /// {on_bytes_received} to tell V8 that there will be no more bytes. {Finish}
    /// must not be called after {Abort} has been called already.
    /// If {set_has_compiled_module_bytes()} was called before, a {caching_callback}
    /// can be passed which can inspect the full received wire bytes and set cached
    /// module bytes which will be deserialized then. This callback will happen
    /// synchronously within this call; the callback is not stored.
    pub unsafe fn finish(
        this: *mut Self,
        caching_callback: *const function_8_2<
            unsafe extern "C" fn(*const __policy_storage, *mut ModuleCachingInterface),
        >,
    ) {
        WasmStreamingImpl::finish((*this).impl_.arrow(), caching_callback);
    }
}

pub unsafe fn wasm_streaming_abort_for_cxx(i0: usize, i1: usize) -> usize {
    WasmStreaming::abort(i0 as *mut WasmStreaming, rt::from_c_words::<MaybeLocal<Value>, 1>([i1]));
    0
}

pub unsafe fn wasm_streaming_set_has_compiled_module_bytes_for_cxx(i0: usize) -> usize {
    WasmStreaming::set_has_compiled_module_bytes(i0 as *mut WasmStreaming);
    0
}

pub unsafe fn wasm_streaming_set_more_functions_can_be_serialized_callback_for_cxx(i0: usize, i1: usize) -> usize {
    WasmStreaming::set_more_functions_can_be_serialized_callback(
        i0 as *mut WasmStreaming,
        i1 as *mut function_8_2<unsafe extern "C" fn(*const __policy_storage, *mut CompiledWasmModule)>,
    );
    0
}

impl WasmStreaming {
    /// Sets a callback which is called whenever a significant number of new
    /// functions are ready for serialization.
    pub unsafe fn set_more_functions_can_be_serialized_callback(
        this: *mut Self,
        callback: *mut function_8_2<unsafe extern "C" fn(*const __policy_storage, *mut CompiledWasmModule)>,
    ) {
        WasmStreamingImpl::set_more_functions_can_be_serialized_callback(
            (*this).impl_.arrow(),
            &mut rt::scoped(
                function_8_2::<unsafe extern "C" fn(*const __policy_storage, *mut CompiledWasmModule)>::new_move(
                    callback,
                ),
            )
            .0,
        );
    }
}

pub unsafe fn wasm_streaming_set_url_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    WasmStreaming::set_url(i0 as *mut WasmStreaming, i1 as *const i8, i2 as usize);
    0
}

pub unsafe fn wasm_streaming_unpack_for_cxx(i0: usize, i1: usize) -> [usize; 2] {
    let r = WasmStreaming::unpack(i0 as *mut v8_isolate::Isolate, rt::from_c_words::<Local<Data>, 1>([i1]));
    rt::c_words::<shared_ptr<WasmStreaming>, 2>(r)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImplResolver {
    pub base: CompilationResultResolver,
    pub callback: function_8_2<unsafe extern "C" fn(*const __policy_storage, *mut VariantWasmModuleObject)>,
}

impl ImplResolver {
    #[inline]
    pub unsafe fn on_compilation_succeeded(this: *mut Self, result: DirectHandle<WasmModuleObject>) {
        function_8_2::<unsafe extern "C" fn(*const __policy_storage, *mut VariantWasmModuleObject)>::call_wasm_module_object(&raw const (*this).callback, VariantWasmModuleObject::from_0::<Local<v8_wasm::WasmModuleObject>, Local<v8_wasm::WasmModuleObject>>(Utils::to_local_wasm_module_object(result)));
    }

    #[inline]
    pub unsafe fn on_compilation_failed(this: *mut Self, error_reason: DirectHandle<JSAny>) {
        function_8_2::<unsafe extern "C" fn(*const __policy_storage, *mut VariantWasmModuleObject)>::call_wasm_module_object(&raw const (*this).callback, VariantWasmModuleObject::new::<Local<Value>, Local<Value>>(Utils::to_local_object(DirectHandle::<Object>::from_direct_handle_js_any(error_reason))));
    }
}

impl WasmModuleCompilationImpl {
    #[inline]
    pub unsafe fn finish(
        this: *mut Self,
        isolate: *mut v8_isolate::Isolate,
        caching_callback: *const function_8_2<
            unsafe extern "C" fn(*const __policy_storage, *mut ModuleCachingInterface),
        >,
        resolution_callback: *const function_8_2<
            unsafe extern "C" fn(*const __policy_storage, *mut VariantWasmModuleObject),
        >,
    ) {
        function_8_2::<unsafe extern "C" fn(*const __policy_storage, *mut VariantWasmModuleObject)>::assign(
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
    pub unsafe fn set_more_functions_can_be_serialized_callback(
        this: *mut Self,
        callback: *mut function_8_2<unsafe extern "C" fn(*const __policy_storage, *mut CompiledWasmModule)>,
    ) {
        {
            rt::temp!(t, ImplSetMoreFunctionsCanBeSerializedCallbackClosure);
            rt::temp!(t_2, function<*const __policy_storage, *const shared_ptr<NativeModule>>);
            StreamingDecoder::set_more_functions_can_be_serialized_callback((*this).streaming_decoder.arrow(), {
                function::<*const __policy_storage, *const shared_ptr<NativeModule>>::construct_2::<
                    *mut ImplSetMoreFunctionsCanBeSerializedCallbackClosure,
                    ImplSetMoreFunctionsCanBeSerializedCallbackClosure,
                >(t_2.p(), {
                    *t.p() =
                        ImplSetMoreFunctionsCanBeSerializedCallbackClosure {
                            callback: function_8_2::<
                                unsafe extern "C" fn(*const __policy_storage, *mut CompiledWasmModule),
                            >::new_move(callback),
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
    pub callback: function_8_2<unsafe extern "C" fn(*const __policy_storage, *mut CompiledWasmModule)>,
    pub url: shared_ptr<string, *const string>,
}

impl ImplSetMoreFunctionsCanBeSerializedCallbackClosure {
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self {
            callback: function_8_2::<unsafe extern "C" fn(*const __policy_storage, *mut CompiledWasmModule)>::new_copy(
                &raw const (*other).callback,
            ),
            url: shared_ptr::<string, *const string>::new_copy((*other).url),
        }
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self {
            callback: function_8_2::<unsafe extern "C" fn(*const __policy_storage, *mut CompiledWasmModule)>::new_move(
                &raw mut (*other).callback,
            ),
            url: shared_ptr::<string, *const string>::new_move(&raw mut (*other).url),
        }
    }

    #[inline]
    pub unsafe fn call(this: *const Self, native_module: shared_ptr<NativeModule>) {
        {
            rt::temp!(t, string);
            rt::temp!(t_2, CompiledWasmModule);
            CompiledWasmModule::construct(t_2.p(), <shared_ptr<NativeModule>>::new_copy(native_module), {
                *t.p() = string::new_copy((*this).url.deref());
                t.live()
            });
            function_8_2::<unsafe extern "C" fn(*const __policy_storage, *mut CompiledWasmModule)>::call_2(
                &raw const (*this).callback,
                t_2.live(),
            );
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        shared_ptr::<string, *const string>::destroy(&raw mut (*this).url);
        function_8_2::<unsafe extern "C" fn(*const __policy_storage, *mut CompiledWasmModule)>::destroy(
            &raw mut (*this).callback,
        );
    }
}

impl ImplResolver {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: CompilationResultResolver::new(),
            callback: function_8_2::<unsafe extern "C" fn(*const __policy_storage, *mut VariantWasmModuleObject)>::new(
            ),
        };
        this.base.vptr = rt::table!(IMPL_RESOLVER_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        function_8_2::<unsafe extern "C" fn(*const __policy_storage, *mut VariantWasmModuleObject)>::destroy(
            &raw mut (*this).callback,
        );
        CompilationResultResolver::destroy(this as *mut CompilationResultResolver);
    }
}

pub unsafe fn wasm_module_compilation_construct_for_cxx(i0: usize, i1: usize) -> usize {
    WasmModuleCompilation::construct(i0 as *mut WasmModuleCompilation, i1 as *const WasmModuleObjectCompileOptions);
    0
}

pub unsafe fn wasm_module_compilation_destroy_for_cxx(i0: usize) -> usize {
    WasmModuleCompilation::destroy(i0 as *mut WasmModuleCompilation);
    0
}

pub unsafe fn wasm_module_compilation_on_bytes_received_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    WasmModuleCompilation::on_bytes_received(i0 as *mut WasmModuleCompilation, i1 as *const u8, i2 as usize);
    0
}

pub unsafe fn wasm_module_compilation_finish_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    WasmModuleCompilation::finish(
        i0 as *mut WasmModuleCompilation,
        i1 as *mut v8_isolate::Isolate,
        i2 as *const function_8_2<unsafe extern "C" fn(*const __policy_storage, *mut ModuleCachingInterface)>,
        i3 as *const function_8_2<unsafe extern "C" fn(*const __policy_storage, *mut VariantWasmModuleObject)>,
    );
    0
}

impl WasmModuleCompilation {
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
        caching_callback: *const function_8_2<
            unsafe extern "C" fn(*const __policy_storage, *mut ModuleCachingInterface),
        >,
        resolution_callback: *const function_8_2<
            unsafe extern "C" fn(*const __policy_storage, *mut VariantWasmModuleObject),
        >,
    ) {
        WasmModuleCompilationImpl::finish((*this).impl_.arrow(), isolate, caching_callback, resolution_callback);
    }
}

pub unsafe fn wasm_module_compilation_abort_for_cxx(i0: usize) -> usize {
    WasmModuleCompilation::abort(i0 as *mut WasmModuleCompilation);
    0
}

pub unsafe fn wasm_module_compilation_set_has_compiled_module_bytes_for_cxx(i0: usize) -> usize {
    WasmModuleCompilation::set_has_compiled_module_bytes(i0 as *mut WasmModuleCompilation);
    0
}

pub unsafe fn wasm_module_compilation_set_more_functions_can_be_serialized_callback_for_cxx(
    i0: usize,
    i1: usize,
) -> usize {
    WasmModuleCompilation::set_more_functions_can_be_serialized_callback(
        i0 as *mut WasmModuleCompilation,
        i1 as *mut function_8_2<unsafe extern "C" fn(*const __policy_storage, *mut CompiledWasmModule)>,
    );
    0
}

impl WasmModuleCompilation {
    /// Sets a callback which is called whenever a significant number of new
    /// functions are ready for serialization.
    pub unsafe fn set_more_functions_can_be_serialized_callback(
        this: *mut Self,
        callback: *mut function_8_2<unsafe extern "C" fn(*const __policy_storage, *mut CompiledWasmModule)>,
    ) {
        WasmModuleCompilationImpl::set_more_functions_can_be_serialized_callback(
            (*this).impl_.arrow(),
            &mut rt::scoped(
                function_8_2::<unsafe extern "C" fn(*const __policy_storage, *mut CompiledWasmModule)>::new_move(
                    callback,
                ),
            )
            .0,
        );
    }
}

pub unsafe fn wasm_module_compilation_set_url_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    WasmModuleCompilation::set_url(i0 as *mut WasmModuleCompilation, i1 as *const i8, i2 as usize);
    0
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
    callback: Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, usize) -> bool>,
    deprecated_callback: Option<unsafe extern "C" fn(*const FunctionCallbackInfo<Value>) -> bool>,
    args: BuiltinArguments,
) -> bool {
    let arg0 = DirectHandle::<Object>::from_handle(args.at_or_undefined(isolate, 1));
    if callback.is_some()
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
    values[FunctionCallbackArguments::ARGC_INDEX as usize] = 1;
    values[FunctionCallbackArguments::ISOLATE_INDEX as usize] = isolate as usize;
    values[FunctionCallbackArguments::FIRST_JS_ARGUMENT_INDEX as usize] = arg0.deref_object().base.ptr();
    rt::known(deprecated_callback)(&raw mut values as *const FunctionCallbackInfo<Value>)
}

pub unsafe extern "C" fn wasm_streaming_callback_for_testing_c(p0: *const FunctionCallbackInfo<Value>) {
    wasm_streaming_callback_for_testing(p0)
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
        &mut rt::scoped(
            function_8_2::<unsafe extern "C" fn(*const __policy_storage, *mut ModuleCachingInterface)>::new(),
        )
        .0,
    );
    check!(!ErrorThrower::error(thrower), c"!thrower.error()");
}

pub unsafe extern "C" fn wasm_streaming_start_callback_c(p0: *const FunctionCallbackInfo<Value>) {
    wasm_streaming_start_callback(p0)
}

pub unsafe extern "C" fn wasm_streaming_promise_failed_callback_c(p0: *const FunctionCallbackInfo<Value>) {
    wasm_streaming_promise_failed_callback(p0)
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
        CompilationResultResolver::on_compilation_failed(
            resolver.arrow(),
            DirectHandle::<JSAny>::from_direct_handle_js_object(ErrorThrower::reify(thrower)),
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
        let exception = DirectHandle::<JSAny>::with_object_tagged(
            cast::<TaggedObject, TaggedUnion<JSAny, TaggedObject>, JSAny, Object>(Isolate::exception(i_isolate)),
            i_isolate,
        );
        Isolate::clear_exception(i_isolate);
        CompilationResultResolver::on_compilation_failed(resolver.arrow(), exception);
        return;
    }
    // Allocate the streaming decoder in a CppGCManaged so we can pass it to the
    // embedder.
    rt::scoped!(
        shared_ptr<WasmStreaming>,
        streaming = make_shared::<
            *mut unique_ptr<WasmStreamingImpl, default_delete<WasmStreamingImpl>>,
            WasmStreaming,
            unique_ptr<WasmStreamingImpl, default_delete<WasmStreamingImpl>>,
        >(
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
            Some(wasm_streaming_start_callback_c),
            callback_data,
            1,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
        ),
        &raw mut compile_callback,
    ) || !MaybeLocal::<Function>::to_local(
        &Function::make(
            context,
            Some(wasm_streaming_promise_failed_callback_c),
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

pub unsafe extern "C" fn web_assembly_compile_streaming_c(p0: *const FunctionCallbackInfo<Value>) {
    web_assembly_compile_streaming(p0)
}

pub unsafe extern "C" fn web_assembly_instantiate_streaming_c(p0: *const FunctionCallbackInfo<Value>) {
    web_assembly_instantiate_streaming(p0)
}

impl WebAssemblyInstantiateImplClosure {
    pub unsafe extern "C" fn __invoke_c(p0: *const FunctionCallbackInfo<Value>) { Self::__invoke(p0) }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe extern "C" fn(*const FunctionCallbackInfo<Value>)> {
        Some(Self::__invoke_c)
    }
}

impl WebAssemblyInstantiateImplClosure_2 {
    pub unsafe extern "C" fn __invoke_c(p0: *const FunctionCallbackInfo<Value>) { Self::__invoke(p0) }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe extern "C" fn(*const FunctionCallbackInfo<Value>)> {
        Some(Self::__invoke_c)
    }
}

pub unsafe extern "C" fn web_assembly_promising_c(p0: *const FunctionCallbackInfo<Value>) { web_assembly_promising(p0) }

/// TODO(titzer): we use the API to create the function template because the
/// internal guts are too ugly to replicate here.
pub unsafe fn new_function_template(
    isolate: *mut Isolate,
    func: Option<unsafe extern "C" fn(*const FunctionCallbackInfo<Value>)>,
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
    func: Option<unsafe extern "C" fn(*const FunctionCallbackInfo<Value>)>,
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
    func: Option<unsafe extern "C" fn(*const FunctionCallbackInfo<Value>)>,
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

pub unsafe fn install_getter(
    isolate: *mut Isolate,
    object: DirectHandle<JSObject>,
    str_: *const i8,
    func: Option<unsafe extern "C" fn(*const FunctionCallbackInfo<Value>)>,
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

pub unsafe fn install_getter_setter(
    isolate: *mut Isolate,
    object: DirectHandle<JSObject>,
    str_: *const i8,
    getter: Option<unsafe extern "C" fn(*const FunctionCallbackInfo<Value>)>,
    setter: Option<unsafe extern "C" fn(*const FunctionCallbackInfo<Value>)>,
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
            Some(web_assembly_compile_c),
            1,
            SideEffectType::HasSideEffect,
        );
        install_func(
            isolate,
            webassembly,
            c"validate".as_ptr(),
            Some(web_assembly_validate_c),
            1,
            SideEffectType::HasSideEffect,
        );
        install_func(
            isolate,
            webassembly,
            c"instantiate".as_ptr(),
            Some(web_assembly_instantiate_c),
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
        install_getter(isolate, instance_proto, c"exports".as_ptr(), Some(web_assembly_instance_get_exports_c));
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
        install_getter(isolate, table_proto, c"length".as_ptr(), Some(web_assembly_table_get_length_c));
        install_func(
            isolate,
            table_proto,
            c"grow".as_ptr(),
            Some(web_assembly_table_grow_c),
            1,
            SideEffectType::HasSideEffect,
        );
        install_func(
            isolate,
            table_proto,
            c"set".as_ptr(),
            Some(web_assembly_table_set_c),
            1,
            SideEffectType::HasSideEffect,
        );
        install_func(
            isolate,
            table_proto,
            c"get".as_ptr(),
            Some(web_assembly_table_get_c),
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
            Some(web_assembly_memory_grow_c),
            1,
            SideEffectType::HasSideEffect,
        );
        install_getter(isolate, memory_proto, c"buffer".as_ptr(), Some(web_assembly_memory_get_buffer_c));
        install_func(
            isolate,
            memory_proto,
            c"toFixedLengthBuffer".as_ptr(),
            Some(web_assembly_memory_to_fixed_length_buffer_c),
            0,
            SideEffectType::HasSideEffect,
        );
        install_func(
            isolate,
            memory_proto,
            c"toResizableBuffer".as_ptr(),
            Some(web_assembly_memory_to_resizable_buffer_c),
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
            Some(web_assembly_global_value_of_c),
            0,
            SideEffectType::HasNoSideEffect,
        );
        install_getter_setter(
            isolate,
            global_proto,
            c"value".as_ptr(),
            Some(web_assembly_global_get_value_c),
            Some(web_assembly_global_set_value_c),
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
            Some(web_assembly_exception_get_arg_c),
            2,
            SideEffectType::HasSideEffect,
        );
        install_func(
            isolate,
            exception_proto,
            c"is".as_ptr(),
            Some(web_assembly_exception_is_c),
            1,
            SideEffectType::HasSideEffect,
        );
        install_getter(isolate, exception_proto, c"stack".as_ptr(), Some(web_assembly_exception_get_stack_c));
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

impl WasmJs {
    pub unsafe fn install_module(isolate: *mut Isolate, webassembly: DirectHandle<JSObject>) {
        let global = DirectHandle::<JSGlobalObject>::from_handle(Isolate::global_object(isolate));
        let native_context = DirectHandle::<NativeContext>::with_object(
            JSGlobalObject::native_context(global.arrow().arrow().arrow()),
            isolate,
        );
        let module_constructor: DirectHandle<JSFunction>;
        if V8_FLAGS.js_source_phase_imports.to_bool() {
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
                DirectHandle::<JSPrototype>::from_direct_handle_js_function(direct_handle_tagged::<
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
        if V8_FLAGS.js_source_phase_imports.to_bool() {
            // Object.getPrototypeOf(WebAssembly.Module.prototype) ===
            // %AbstractModuleSource.prototype%.
            JSObject::force_set_prototype(
                isolate,
                module_proto,
                DirectHandle::<JSPrototype>::from_direct_handle_js_object(direct_handle_tagged::<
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
            Some(web_assembly_module_imports_c),
            1,
            SideEffectType::HasNoSideEffect,
        );
        install_func(
            isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(module_constructor),
            c"exports".as_ptr(),
            Some(web_assembly_module_exports_c),
            1,
            SideEffectType::HasNoSideEffect,
        );
        install_func(
            isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(module_constructor),
            c"customSections".as_ptr(),
            Some(web_assembly_module_custom_sections_c),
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
        if V8_FLAGS.js_source_phase_imports.to_bool() {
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
        let expose_wasm = !V8_FLAGS.jitless.to_bool()
            || V8_FLAGS.correctness_fuzzer_suppressions.to_bool()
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
        if V8_FLAGS.wasm_test_streaming.to_bool() {
            Isolate::set_wasm_streaming_callback(isolate, Some(wasm_streaming_callback_for_testing_c));
        }
        if Isolate::wasm_streaming_callback(isolate).is_some() {
            install_func(
                isolate,
                webassembly,
                c"compileStreaming".as_ptr(),
                Some(web_assembly_compile_streaming_c),
                1,
                SideEffectType::HasSideEffect,
            );
            install_func(
                isolate,
                webassembly,
                c"instantiateStreaming".as_ptr(),
                Some(web_assembly_instantiate_streaming_c),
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
            Some(web_assembly_promising_c),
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
            Some(web_assembly_memory_map_descriptor_c),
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
                Some(web_assembly_memory_map_descriptor_map_c),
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
                Some(web_assembly_memory_map_descriptor_unmap_c),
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
