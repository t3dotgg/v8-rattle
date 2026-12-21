// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-js.cc, src/wasm/wasm-js.h
// What libv8.so has in another form than src/wasm/wasm_js.rs, or alone.

use super::*;
use crate::lib::functional::function_10_2;

pub unsafe extern "C" fn web_assembly_compile_c(p0: *const FunctionCallbackInfo<Value>) {
    web_assembly_compile(Ptr::new(p0))
}

pub unsafe extern "C" fn web_assembly_exception_get_arg_c(p0: *const FunctionCallbackInfo<Value>) {
    web_assembly_exception_get_arg(Ptr::new(p0))
}

pub unsafe extern "C" fn web_assembly_exception_get_stack_c(p0: *const FunctionCallbackInfo<Value>) {
    web_assembly_exception_get_stack(Ptr::new(p0))
}

pub unsafe extern "C" fn web_assembly_exception_is_c(p0: *const FunctionCallbackInfo<Value>) {
    web_assembly_exception_is(Ptr::new(p0))
}

pub unsafe extern "C" fn web_assembly_global_get_value_c(p0: *const FunctionCallbackInfo<Value>) {
    web_assembly_global_get_value(Ptr::new(p0))
}

pub unsafe extern "C" fn web_assembly_global_set_value_c(p0: *const FunctionCallbackInfo<Value>) {
    web_assembly_global_set_value(Ptr::new(p0))
}

pub unsafe extern "C" fn web_assembly_global_value_of_c(p0: *const FunctionCallbackInfo<Value>) {
    web_assembly_global_value_of(Ptr::new(p0))
}

pub unsafe extern "C" fn web_assembly_instance_get_exports_c(p0: *const FunctionCallbackInfo<Value>) {
    web_assembly_instance_get_exports(Ptr::new(p0))
}

pub unsafe extern "C" fn web_assembly_instantiate_c(p0: *const FunctionCallbackInfo<Value>) {
    web_assembly_instantiate(Ptr::new(p0))
}

pub unsafe extern "C" fn web_assembly_memory_get_buffer_c(p0: *const FunctionCallbackInfo<Value>) {
    web_assembly_memory_get_buffer(Ptr::new(p0))
}

pub unsafe extern "C" fn web_assembly_memory_grow_c(p0: *const FunctionCallbackInfo<Value>) {
    web_assembly_memory_grow(Ptr::new(p0))
}

pub unsafe extern "C" fn web_assembly_memory_map_descriptor_c(p0: *const FunctionCallbackInfo<Value>) {
    web_assembly_memory_map_descriptor(Ptr::new(p0))
}

pub unsafe extern "C" fn web_assembly_memory_map_descriptor_map_c(p0: *const FunctionCallbackInfo<Value>) {
    web_assembly_memory_map_descriptor_map(Ptr::new(p0))
}

pub unsafe extern "C" fn web_assembly_memory_map_descriptor_unmap_c(p0: *const FunctionCallbackInfo<Value>) {
    web_assembly_memory_map_descriptor_unmap(Ptr::new(p0))
}

pub unsafe extern "C" fn web_assembly_memory_to_fixed_length_buffer_c(p0: *const FunctionCallbackInfo<Value>) {
    web_assembly_memory_to_fixed_length_buffer(Ptr::new(p0))
}

pub unsafe extern "C" fn web_assembly_memory_to_resizable_buffer_c(p0: *const FunctionCallbackInfo<Value>) {
    web_assembly_memory_to_resizable_buffer(Ptr::new(p0))
}

pub unsafe extern "C" fn web_assembly_module_custom_sections_c(p0: *const FunctionCallbackInfo<Value>) {
    web_assembly_module_custom_sections(Ptr::new(p0))
}

pub unsafe extern "C" fn web_assembly_module_exports_c(p0: *const FunctionCallbackInfo<Value>) {
    web_assembly_module_exports(Ptr::new(p0))
}

pub unsafe extern "C" fn web_assembly_module_imports_c(p0: *const FunctionCallbackInfo<Value>) {
    web_assembly_module_imports(Ptr::new(p0))
}

pub unsafe extern "C" fn web_assembly_table_get_c(p0: *const FunctionCallbackInfo<Value>) {
    web_assembly_table_get(Ptr::new(p0))
}

pub unsafe extern "C" fn web_assembly_table_get_length_c(p0: *const FunctionCallbackInfo<Value>) {
    web_assembly_table_get_length(Ptr::new(p0))
}

pub unsafe extern "C" fn web_assembly_table_grow_c(p0: *const FunctionCallbackInfo<Value>) {
    web_assembly_table_grow(Ptr::new(p0))
}

pub unsafe extern "C" fn web_assembly_table_set_c(p0: *const FunctionCallbackInfo<Value>) {
    web_assembly_table_set(Ptr::new(p0))
}

pub unsafe extern "C" fn web_assembly_validate_c(p0: *const FunctionCallbackInfo<Value>) {
    web_assembly_validate(Ptr::new(p0))
}

impl WasmStreamingImpl {
    #[inline]
    pub unsafe fn finish(&self, caching_callback: Ptr<function_10_2<ModuleCachingInterface>>) {
        // Finish can only be called on the main thread of the isolate.
        let _cmp = cmp_eq_impl_lhs_thread_id(self.i_isolate.thread_id(), ThreadId::current());
        rt::check!(_cmp, v8_fatal, c"i_isolate_->thread_id() == base::ThreadId::Current()");
        // Hold a local reference in case the embedder destroys `WasmStreaming`
        // inside `caching_callback`.
        rt::scoped!(shared_ptr<StreamingDecoder>, streaming_decoder = shared_ptr::new_copy(self.streaming_decoder));
        streaming_decoder.finish(caching_callback, false);
    }

    #[inline]
    pub unsafe fn set_more_functions_can_be_serialized_callback(
        &self,
        callback: Ptr<function_10_2<CompiledWasmModule>>,
    ) {
        rt::temp!(t, WasmStreamingImplSetMoreFunctionsCanBeSerializedCallbackClosure);
        rt::temp!(t_2, function<*const __policy_storage, *const shared_ptr<NativeModule>>);
        self.streaming_decoder.set_more_functions_can_be_serialized_callback({
            *t.p().m() = WasmStreamingImplSetMoreFunctionsCanBeSerializedCallbackClosure { callback: function_10_2::<CompiledWasmModule>::new_move(callback), url: self.streaming_decoder.shared_url() };
            t_2.p().construct_2::<WasmStreamingImplSetMoreFunctionsCanBeSerializedCallbackClosure, Ptr<WasmStreamingImplSetMoreFunctionsCanBeSerializedCallbackClosure>>(t.live());
            t_2.live()
        });
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingImplSetMoreFunctionsCanBeSerializedCallbackClosure {
    pub callback: function_10_2<CompiledWasmModule>,
    pub url: shared_ptr<string>,
}

impl WasmStreamingImplSetMoreFunctionsCanBeSerializedCallbackClosure {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self {
            callback: function_10_2::<CompiledWasmModule>::new_move(other.callback.p()),
            url: shared_ptr::new_move(other.url.p()),
        }
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self { callback: function_10_2::new_copy(other.callback.p()), url: shared_ptr::new_copy(other.url) }
    }
}

pub unsafe fn wasm_streaming_construct_for_cxx(i0: usize, i1: usize) -> usize {
    WasmStreaming::construct(
        rt::this(Ptr::new(i0 as *mut WasmStreaming)),
        rt::from_c_words::<unique_ptr<WasmStreamingImpl, default_delete<WasmStreamingImpl>>, 1>([i1]),
    );
    0
}

pub unsafe fn wasm_streaming_destroy_for_cxx(i0: usize) -> usize {
    WasmStreaming::destroy(rt::this(Ptr::new(i0 as *mut WasmStreaming)));
    0
}

pub unsafe fn wasm_streaming_on_bytes_received_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    WasmStreaming::on_bytes_received(
        rt::this(Ptr::new(i0 as *mut WasmStreaming)),
        Ptr::new(i1 as *mut u8),
        i2 as usize,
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
    pub unsafe fn finish(&self, caching_callback: Ptr<function_10_2<ModuleCachingInterface>>) {
        self.impl_.finish(caching_callback);
    }
}

pub unsafe fn wasm_streaming_finish_for_cxx(i0: usize, i1: usize) -> usize {
    WasmStreaming::finish(
        rt::this(Ptr::new(i0 as *mut WasmStreaming)),
        Ptr::new(i1 as *mut function_10_2<ModuleCachingInterface>),
    );
    0
}

pub unsafe fn wasm_streaming_abort_for_cxx(i0: usize, i1: usize) -> usize {
    WasmStreaming::abort(rt::this(Ptr::new(i0 as *mut WasmStreaming)), rt::from_c_words::<MaybeLocal<Value>, 1>([i1]));
    0
}

pub unsafe fn wasm_streaming_set_has_compiled_module_bytes_for_cxx(i0: usize) -> usize {
    WasmStreaming::set_has_compiled_module_bytes(rt::this(Ptr::new(i0 as *mut WasmStreaming)));
    0
}

impl WasmStreaming {
    /// Sets a callback which is called whenever a significant number of new
    /// functions are ready for serialization.
    pub unsafe fn set_more_functions_can_be_serialized_callback(
        &self,
        callback: Ptr<function_10_2<CompiledWasmModule>>,
    ) {
        self.impl_.set_more_functions_can_be_serialized_callback(Ptr::to(
            &mut rt::scoped(function_10_2::<CompiledWasmModule>::new_move(callback)).0,
        ));
    }
}

pub unsafe fn wasm_streaming_set_more_functions_can_be_serialized_callback_for_cxx(i0: usize, i1: usize) -> usize {
    WasmStreaming::set_more_functions_can_be_serialized_callback(
        rt::this(Ptr::new(i0 as *mut WasmStreaming)),
        Ptr::new(i1 as *mut function_10_2<CompiledWasmModule>),
    );
    0
}

pub unsafe fn wasm_streaming_set_url_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    WasmStreaming::set_url(rt::this(Ptr::new(i0 as *mut WasmStreaming)), Ptr::new(i1 as *mut i8), i2 as usize);
    0
}

pub unsafe fn wasm_streaming_unpack_for_cxx(i0: usize, i1: usize) -> [usize; 2] {
    let r = WasmStreaming::unpack(Ptr::new(i0 as *mut v8_isolate::Isolate), rt::from_c_words::<Local<Data>, 1>([i1]));
    rt::c_words::<shared_ptr<WasmStreaming>, 2>(r)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImplResolver {
    pub base: CompilationResultResolver,
    pub callback: function_10_2<VariantWasmModuleObject>,
}

impl WasmModuleCompilationImpl {
    #[inline]
    pub unsafe fn finish(
        &self,
        isolate: Ptr<v8_isolate::Isolate>,
        caching_callback: Ptr<function_10_2<ModuleCachingInterface>>,
        resolution_callback: Ptr<function_10_2<VariantWasmModuleObject>>,
    ) {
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
    pub unsafe fn set_more_functions_can_be_serialized_callback(
        &self,
        callback: Ptr<function_10_2<CompiledWasmModule>>,
    ) {
        rt::temp!(t, ImplSetMoreFunctionsCanBeSerializedCallbackClosure);
        rt::temp!(t_2, function<*const __policy_storage, *const shared_ptr<NativeModule>>);
        self.streaming_decoder.set_more_functions_can_be_serialized_callback({
            *t.p().m() = ImplSetMoreFunctionsCanBeSerializedCallbackClosure { callback: function_10_2::<CompiledWasmModule>::new_move(callback), url: self.streaming_decoder.shared_url() };
            t_2.p().construct_2::<ImplSetMoreFunctionsCanBeSerializedCallbackClosure, Ptr<ImplSetMoreFunctionsCanBeSerializedCallbackClosure>>(t.live());
            t_2.live()
        });
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImplSetMoreFunctionsCanBeSerializedCallbackClosure {
    pub callback: function_10_2<CompiledWasmModule>,
    pub url: shared_ptr<string>,
}

impl ImplSetMoreFunctionsCanBeSerializedCallbackClosure {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self {
            callback: function_10_2::<CompiledWasmModule>::new_move(other.callback.p()),
            url: shared_ptr::new_move(other.url.p()),
        }
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self { callback: function_10_2::new_copy(other.callback.p()), url: shared_ptr::new_copy(other.url) }
    }
}

impl ImplResolver {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: CompilationResultResolver::new(), callback: function_10_2::new() };
        this.vptr = Ptr::new(rt::table!(IMPL_RESOLVER_VTABLE));
        this
    }
}

pub unsafe fn wasm_module_compilation_construct_for_cxx(i0: usize, i1: usize) -> usize {
    WasmModuleCompilation::construct(
        rt::this(Ptr::new(i0 as *mut WasmModuleCompilation)),
        Ptr::new(i1 as *mut WasmModuleObjectCompileOptions),
    );
    0
}

pub unsafe fn wasm_module_compilation_destroy_for_cxx(i0: usize) -> usize {
    WasmModuleCompilation::destroy(rt::this(Ptr::new(i0 as *mut WasmModuleCompilation)));
    0
}

pub unsafe fn wasm_module_compilation_on_bytes_received_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    WasmModuleCompilation::on_bytes_received(
        rt::this(Ptr::new(i0 as *mut WasmModuleCompilation)),
        Ptr::new(i1 as *mut u8),
        i2 as usize,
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
        &self,
        isolate: Ptr<v8_isolate::Isolate>,
        caching_callback: Ptr<function_10_2<ModuleCachingInterface>>,
        resolution_callback: Ptr<function_10_2<VariantWasmModuleObject>>,
    ) {
        self.impl_.finish(isolate, caching_callback, resolution_callback);
    }
}

pub unsafe fn wasm_module_compilation_finish_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    WasmModuleCompilation::finish(
        rt::this(Ptr::new(i0 as *mut WasmModuleCompilation)),
        Ptr::new(i1 as *mut v8_isolate::Isolate),
        Ptr::new(i2 as *mut function_10_2<ModuleCachingInterface>),
        Ptr::new(i3 as *mut function_10_2<VariantWasmModuleObject>),
    );
    0
}

pub unsafe fn wasm_module_compilation_abort_for_cxx(i0: usize) -> usize {
    WasmModuleCompilation::abort(rt::this(Ptr::new(i0 as *mut WasmModuleCompilation)));
    0
}

pub unsafe fn wasm_module_compilation_set_has_compiled_module_bytes_for_cxx(i0: usize) -> usize {
    WasmModuleCompilation::set_has_compiled_module_bytes(rt::this(Ptr::new(i0 as *mut WasmModuleCompilation)));
    0
}

impl WasmModuleCompilation {
    /// Sets a callback which is called whenever a significant number of new
    /// functions are ready for serialization.
    pub unsafe fn set_more_functions_can_be_serialized_callback(
        &self,
        callback: Ptr<function_10_2<CompiledWasmModule>>,
    ) {
        self.impl_.set_more_functions_can_be_serialized_callback(Ptr::to(
            &mut rt::scoped(function_10_2::<CompiledWasmModule>::new_move(callback)).0,
        ));
    }
}

pub unsafe fn wasm_module_compilation_set_more_functions_can_be_serialized_callback_for_cxx(
    i0: usize,
    i1: usize,
) -> usize {
    WasmModuleCompilation::set_more_functions_can_be_serialized_callback(
        rt::this(Ptr::new(i0 as *mut WasmModuleCompilation)),
        Ptr::new(i1 as *mut function_10_2<CompiledWasmModule>),
    );
    0
}

pub unsafe fn wasm_module_compilation_set_url_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    WasmModuleCompilation::set_url(
        rt::this(Ptr::new(i0 as *mut WasmModuleCompilation)),
        Ptr::new(i1 as *mut i8),
        i2 as usize,
    );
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
    isolate: Ptr<Isolate>,
    callback: Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, u64) -> bool>,
    deprecated_callback: Option<unsafe extern "C" fn(*const FunctionCallbackInfo<Value>) -> bool>,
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

pub unsafe extern "C" fn wasm_streaming_callback_for_testing_c(p0: *const FunctionCallbackInfo<Value>) {
    wasm_streaming_callback_for_testing(Ptr::new(p0))
}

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
    streaming.finish(Ptr::to(&mut rt::scoped(function_10_2::<ModuleCachingInterface>::new()).0));
    check!(!thrower.error(), c"!thrower.error()");
}

pub unsafe extern "C" fn wasm_streaming_start_callback_c(p0: *const FunctionCallbackInfo<Value>) {
    wasm_streaming_start_callback(Ptr::new(p0))
}

pub unsafe extern "C" fn wasm_streaming_promise_failed_callback_c(p0: *const FunctionCallbackInfo<Value>) {
    wasm_streaming_promise_failed_callback(Ptr::new(p0))
}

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
    let mut compile_callback = Local::<Function>::new();
    let mut reject_callback = Local::<Function>::new();
    if !Function::make(
        context,
        Some(wasm_streaming_start_callback_c),
        callback_data,
        1,
        ConstructorBehavior::Allow,
        SideEffectType::HasSideEffect,
    )
    .to_local(compile_callback.p())
        || !Function::make(
            context,
            Some(wasm_streaming_promise_failed_callback_c),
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

pub unsafe extern "C" fn web_assembly_compile_streaming_c(p0: *const FunctionCallbackInfo<Value>) {
    web_assembly_compile_streaming(Ptr::new(p0))
}

pub unsafe extern "C" fn web_assembly_instantiate_streaming_c(p0: *const FunctionCallbackInfo<Value>) {
    web_assembly_instantiate_streaming(Ptr::new(p0))
}

impl WebAssemblyInstantiateImplClosure {
    pub unsafe extern "C" fn __invoke_c(p0: *const FunctionCallbackInfo<Value>) { Self::__invoke(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn to_fn(&self) -> Option<unsafe extern "C" fn(*const FunctionCallbackInfo<Value>)> {
        Some(Self::__invoke_c)
    }
}

impl WebAssemblyInstantiateImplClosure_2 {
    pub unsafe extern "C" fn __invoke_c(p0: *const FunctionCallbackInfo<Value>) { Self::__invoke(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn to_fn(&self) -> Option<unsafe extern "C" fn(*const FunctionCallbackInfo<Value>)> {
        Some(Self::__invoke_c)
    }
}

pub unsafe extern "C" fn web_assembly_promising_c(p0: *const FunctionCallbackInfo<Value>) {
    web_assembly_promising(Ptr::new(p0))
}

/// TODO(titzer): we use the API to create the function template because the
/// internal guts are too ugly to replicate here.
pub unsafe fn new_function_template(
    isolate: Ptr<Isolate>,
    func: Option<unsafe extern "C" fn(*const FunctionCallbackInfo<Value>)>,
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

pub unsafe fn create_func(
    isolate: Ptr<Isolate>,
    name: DirectHandle<String>,
    func: Option<unsafe extern "C" fn(*const FunctionCallbackInfo<Value>)>,
    side_effect_type: SideEffectType,
) -> DirectHandle<JSFunction> {
    let temp = new_function_template(isolate, func, side_effect_type);
    let function = <DirectHandle<JSFunction>>::from_handle(
        ApiNatives::instantiate_function(isolate, temp, MaybeDirectHandle::from_direct_handle_string(name))
            .to_handle_checked(),
    );
    function
}

pub unsafe fn install_func(
    isolate: Ptr<Isolate>,
    object: DirectHandle<JSObject>,
    str_: Ptr<i8>,
    func: Option<unsafe extern "C" fn(*const FunctionCallbackInfo<Value>)>,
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

pub unsafe fn install_getter(
    isolate: Ptr<Isolate>,
    object: DirectHandle<JSObject>,
    str_: Ptr<i8>,
    func: Option<unsafe extern "C" fn(*const FunctionCallbackInfo<Value>)>,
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

pub unsafe fn install_getter_setter(
    isolate: Ptr<Isolate>,
    object: DirectHandle<JSObject>,
    str_: Ptr<i8>,
    getter: Option<unsafe extern "C" fn(*const FunctionCallbackInfo<Value>)>,
    setter: Option<unsafe extern "C" fn(*const FunctionCallbackInfo<Value>)>,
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
            Some(web_assembly_compile_c),
            1,
            SideEffectType::HasSideEffect,
        );
        install_func(
            isolate,
            webassembly,
            c"validate".p(),
            Some(web_assembly_validate_c),
            1,
            SideEffectType::HasSideEffect,
        );
        install_func(
            isolate,
            webassembly,
            c"instantiate".p(),
            Some(web_assembly_instantiate_c),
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
        install_getter(isolate, instance_proto, c"exports".p(), Some(web_assembly_instance_get_exports_c));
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
        install_getter(isolate, table_proto, c"length".p(), Some(web_assembly_table_get_length_c));
        install_func(
            isolate,
            table_proto,
            c"grow".p(),
            Some(web_assembly_table_grow_c),
            1,
            SideEffectType::HasSideEffect,
        );
        install_func(
            isolate,
            table_proto,
            c"set".p(),
            Some(web_assembly_table_set_c),
            1,
            SideEffectType::HasSideEffect,
        );
        install_func(
            isolate,
            table_proto,
            c"get".p(),
            Some(web_assembly_table_get_c),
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
            Some(web_assembly_memory_grow_c),
            1,
            SideEffectType::HasSideEffect,
        );
        install_getter(isolate, memory_proto, c"buffer".p(), Some(web_assembly_memory_get_buffer_c));
        install_func(
            isolate,
            memory_proto,
            c"toFixedLengthBuffer".p(),
            Some(web_assembly_memory_to_fixed_length_buffer_c),
            0,
            SideEffectType::HasSideEffect,
        );
        install_func(
            isolate,
            memory_proto,
            c"toResizableBuffer".p(),
            Some(web_assembly_memory_to_resizable_buffer_c),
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
            Some(web_assembly_global_value_of_c),
            0,
            SideEffectType::HasNoSideEffect,
        );
        install_getter_setter(
            isolate,
            global_proto,
            c"value".p(),
            Some(web_assembly_global_get_value_c),
            Some(web_assembly_global_set_value_c),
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
            Some(web_assembly_exception_get_arg_c),
            2,
            SideEffectType::HasSideEffect,
        );
        install_func(
            isolate,
            exception_proto,
            c"is".p(),
            Some(web_assembly_exception_is_c),
            1,
            SideEffectType::HasSideEffect,
        );
        install_getter(isolate, exception_proto, c"stack".p(), Some(web_assembly_exception_get_stack_c));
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

impl WasmJs {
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
            Some(web_assembly_module_imports_c),
            1,
            SideEffectType::HasNoSideEffect,
        );
        install_func(
            isolate,
            DirectHandle::from_direct_handle_js_function(module_constructor),
            c"exports".p(),
            Some(web_assembly_module_exports_c),
            1,
            SideEffectType::HasNoSideEffect,
        );
        install_func(
            isolate,
            DirectHandle::from_direct_handle_js_function(module_constructor),
            c"customSections".p(),
            Some(web_assembly_module_custom_sections_c),
            2,
            SideEffectType::HasNoSideEffect,
        );
    }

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
            isolate.set_wasm_streaming_callback(Some(wasm_streaming_callback_for_testing_c));
        }
        if isolate.wasm_streaming_callback().is_some() {
            install_func(
                isolate,
                webassembly,
                c"compileStreaming".p(),
                Some(web_assembly_compile_streaming_c),
                1,
                SideEffectType::HasSideEffect,
            );
            install_func(
                isolate,
                webassembly,
                c"instantiateStreaming".p(),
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
            Some(web_assembly_promising_c),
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

    pub unsafe fn install_memory_control(
        isolate: Ptr<Isolate>,
        context: DirectHandle<NativeContext>,
        webassembly: DirectHandle<JSObject>,
    ) {
        let v8_isolate = isolate.cast::<v8_isolate::Isolate>();
        let constructor_template = FunctionTemplate::make(
            v8_isolate,
            Some(web_assembly_memory_map_descriptor_c),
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
                Some(web_assembly_memory_map_descriptor_map_c),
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
                Some(web_assembly_memory_map_descriptor_unmap_c),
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
