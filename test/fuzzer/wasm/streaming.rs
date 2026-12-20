// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/fuzzer/wasm/streaming.cc

use crate::include::libplatform::libplatform::message_loop_behavior;
use crate::include::v8_context::Context_Scope;
use crate::include::v8_internal::KB;
use crate::include::v8_isolate::Isolate_Scope;
use crate::include::v8_wasm::WasmStreaming_ModuleCachingInterface;
use crate::lib::__functional::function::{__Cr_function_703b7, __policy_storage};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::shared_ptr::{shared_ptr, weak_ptr};
use crate::lib::__memory::unique_ptr::unique_ptr_i8_array;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::{basic_string, op_eq_i8_char_traits_i8_allocator_i8_string_ref};
use crate::lib::string_view::basic_string_view;
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_T_424_88ed3};
use crate::src::base::unique_array::{UniqueArray, base_UniqueCopyOf_T_189_36b79};
use crate::src::base::vector::base_Vector_d161b;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValue, v8_flags};
use crate::src::handles::handles::{DirectHandle, HandleScope};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::heap::DisableConservativeStackScanningScopeForTesting;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::managed::CppGCManaged_Ptr;
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object;
use crate::src::objects::string::String_;
use crate::src::objects::union::JSAny;
use crate::src::wasm::streaming_decoder::StreamingDecoder;
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_engine::{CompilationResultResolver, GetWasmEngine, WasmEngine};
use crate::src::wasm::wasm_features::{CompileTimeImports, WasmEnabledFeatures};
use crate::src::wasm::wasm_module::WasmModule;
use crate::src::wasm::wasm_objects::WasmModuleObject;
use crate::src::wasm::wasm_result::ErrorThrower;
use crate::test_::common::wasm::fuzzer_common::EnableExperimentalWasmFeatures;
use crate::test_::fuzzer::copies::lib::__memory::shared_ptr::make_shared_TestResolver_Isolate_ptr_ref_0;
use crate::test_::fuzzer::fuzzer_support::FuzzerSupport;

/// Some properties of the compilation result to check. Extend if needed.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilationResult {
    pub failed: bool,
    pub error_message: basic_string<i8>,
    /// If successful:
    pub imported_functions: u32,
    pub declared_functions: u32,
}

impl rt::Destroy for CompilationResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut CompilationResult) { CompilationResult::dtor(this) }
}

impl CompilationResult {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).failed = false;
        <basic_string<i8>>::ctor(&raw mut (*this).error_message);
        (*this).imported_functions = 0;
        (*this).declared_functions = 0;
    }

    #[inline]
    pub unsafe fn ctor_CompilationResult_ref(this: *mut Self, p1: *mut Self) {
        (*this).failed = (*p1).failed;
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).error_message, &raw mut (*p1).error_message);
        (*this).imported_functions = (*p1).imported_functions;
        (*this).declared_functions = (*p1).declared_functions;
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        (*this).failed = (*p1).failed;
        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(
            &raw mut (*this).error_message,
            &raw mut (*p1).error_message,
        );
        (*this).imported_functions = (*p1).imported_functions;
        (*this).declared_functions = (*p1).declared_functions;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).error_message); }

    #[inline]
    pub unsafe fn ForFailure(ret: *mut Self, error_message: *mut basic_string<i8>) {
        (*ret).failed = true;
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*ret).error_message, error_message);
        (*ret).imported_functions = 0;
        (*ret).declared_functions = 0;
    }

    #[inline]
    pub unsafe fn ForSuccess(ret: *mut Self, module: *const WasmModule) {
        (*ret).failed = false;
        <basic_string<i8>>::ctor(&raw mut (*ret).error_message);
        (*ret).imported_functions = (*module).num_imported_functions;
        (*ret).declared_functions = (*module).num_declared_functions;
    }
}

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
    pub isolate_: *mut Isolate,
    pub done_: bool,
    pub failed_: bool,
    pub error_message_: basic_string<i8>,
    pub native_module_: CppGCManaged_Ptr<NativeModule>,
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
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).error_message_);
        CompilationResultResolver::dtor(this as *mut CompilationResultResolver);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        *(this as *mut CompilationResultResolver) = CompilationResultResolver::new();
        (*this).base.vptr = &raw const TestResolver_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_ = isolate;
        (*this).done_ = false;
        (*this).failed_ = false;
        <basic_string<i8>>::ctor(&raw mut (*this).error_message_);
        (*this).native_module_ = CppGCManaged_Ptr::<NativeModule>::new();
    }

    #[inline]
    pub unsafe fn OnCompilationSucceeded(this: *mut Self, module: DirectHandle<WasmModuleObject>) {
        (*this).done_ = true;
        CppGCManaged_Ptr::<NativeModule>::op_assign(
            &raw mut (*this).native_module_,
            &mut rt::scoped(WasmModuleObject::native_module(
                module.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            ))
            .0,
        );
    }

    #[inline]
    pub unsafe fn OnCompilationFailed(this: *mut Self, error_reason: DirectHandle<JSAny>) {
        (*this).done_ = true;
        (*this).failed_ = true;
        let str_ = Object::ToString_JSAny_DirectHandle((*this).isolate_, error_reason).ToHandleChecked();
        <basic_string<i8>>::assign(
            &raw mut (*this).error_message_,
            rt::scoped(String_::ToCString(
                str_.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                std::ptr::null_mut::<usize>(),
            ))
            .0
            .get(),
        );
    }

    #[inline]
    pub unsafe fn done(this: *const Self) -> bool { (*this).done_ }

    #[inline]
    pub unsafe fn failed(this: *const Self) -> bool { (*this).failed_ }

    #[inline]
    pub unsafe fn native_module(this: *mut Self) -> *mut NativeModule {
        CppGCManaged_Ptr::<NativeModule>::raw(&raw mut (*this).native_module_)
    }

    #[inline]
    pub unsafe fn shared_native_module(this: *mut Self) -> shared_ptr<NativeModule> {
        CppGCManaged_Ptr::<NativeModule>::internal_as_shared_ptr_0c017(&raw mut (*this).native_module_)
    }

    #[inline]
    pub unsafe fn error_message(this: *const Self) -> *const basic_string<i8> { &raw const (*this).error_message_ }
}

pub unsafe fn CompileStreaming(
    ret: *mut CompilationResult,
    support: *mut FuzzerSupport,
    enabled_features: WasmEnabledFeatures,
    data: base_Vector_d161b<u8>,
    config: u8,
) {
    let isolate = FuzzerSupport::GetIsolate(support);
    let i_isolate = isolate as *mut Isolate;
    rt::local!(result, CompilationResult);
    CompilationResult::ctor(result);
    let _result = rt::guard(result);
    let mut weak_native_module = weak_ptr::<NativeModule>::new();
    let _weak_native_module = rt::guard(&raw mut weak_native_module);
    {
        let _handle_scope = rt::scoped(HandleScope::new(i_isolate));
        let mut resolver = make_shared_TestResolver_Isolate_ptr_ref_0(i_isolate);
        let _resolver = rt::guard(&raw mut resolver);
        let mut stream: shared_ptr<StreamingDecoder> = {
            rt::temp!(t_1, CompileTimeImports);
            WasmEngine::StartStreamingCompilation(
                GetWasmEngine(),
                enabled_features,
                {
                    CompileTimeImports::ctor(t_1.p());
                    t_1.live()
                },
                c"wasm-streaming-fuzzer".as_ptr(),
                <shared_ptr<CompilationResultResolver>>::__Cr_new_T_407_d4e4d::<TestResolver>(resolver),
            )
        };
        let _stream = rt::guard(&raw mut stream);
        StreamingDecoder::InitializeIsolateSpecificInfo(stream.op_arrow(), i_isolate);
        if data.size() > 0 {
            let split: usize = rt::rem(config as usize, data.size());
            StreamingDecoder::OnBytesReceived(stream.op_arrow(), data.SubVector(0, split));
            StreamingDecoder::OnBytesReceived(stream.op_arrow(), data.SubVectorFrom(split));
        }
        StreamingDecoder::Finish(stream.op_arrow(), &mut rt::scoped(__Cr_function_703b7::<*const __policy_storage, *mut WasmStreaming_ModuleCachingInterface>::__Cr_new_5da57()).0, false);
        // Wait for the promise to resolve or reject.
        while !TestResolver::done(resolver.op_arrow()) {
            FuzzerSupport::PumpMessageLoop(support, message_loop_behavior::kWaitForWork);
            crate::include::v8_isolate::Isolate::PerformMicrotaskCheckpoint(isolate);
        }
        if TestResolver::failed(resolver.op_arrow()) {
            {
                rt::temp!(t_2, basic_string<i8>);
                <basic_string<i8>>::__Cr_ctor_string_ref_366d5(
                    t_2.p(),
                    TestResolver::error_message(resolver.op_arrow()),
                );
                CompilationResult::ForFailure(ret, t_2.live());
            }
            return;
        }
        {
            rt::temp!(t_3, CompilationResult);
            CompilationResult::ForSuccess(
                t_3.p(),
                NativeModule::module(TestResolver::native_module(resolver.op_arrow())),
            );
            CompilationResult::op_assign(result, t_3.live());
        }
        weak_ptr::<NativeModule>::op_assign_1228(
            &raw mut weak_native_module,
            rt::scoped(TestResolver::shared_native_module(resolver.op_arrow())).0,
        );
    }
    // Collect garbage until the native module is collected. This ensures that we
    // recompile the module for sync compilation instead of taking it from the
    // cache.
    // If this turns out to be too slow, we could try to explicitly clear the
    // cache, but we have to be careful not to break other internal assumptions
    // then (because we have several identical modules / scripts).
    while rt::scoped(weak_ptr::<NativeModule>::lock(&raw const weak_native_module)).0.__Cr_to_bool_const_8afed() {
        // We need to invoke GC without stack, otherwise the native module may
        // survive.
        rt::local!(no_stack_scanning, DisableConservativeStackScanningScopeForTesting);
        DisableConservativeStackScanningScopeForTesting::ctor(no_stack_scanning, Isolate::heap(i_isolate));
        let _no_stack_scanning = rt::guard(no_stack_scanning);
        crate::include::v8_isolate::Isolate::RequestGarbageCollectionForTesting(
            isolate,
            crate::include::v8_isolate::Isolate::kFullGarbageCollection,
        );
    }
    CompilationResult::ctor_CompilationResult_ref(ret, result);
}

pub unsafe fn CompileSync(
    ret: *mut CompilationResult,
    isolate: *mut Isolate,
    enabled_features: WasmEnabledFeatures,
    data: base_Vector_d161b<u8>,
) {
    rt::local!(thrower, ErrorThrower);
    ErrorThrower::ctor(thrower, isolate, c"wasm-streaming-fuzzer".as_ptr());
    let _thrower = rt::guard(thrower);
    let mut module_object = DirectHandle::<WasmModuleObject>::new();
    rt::local!(result, CompilationResult);
    CompilationResult::ctor(result);
    let _result = rt::guard(result);
    if {
        rt::temp!(t_1, CompileTimeImports);
        rt::temp!(t_3, UniqueArray<u8>);
        rt::temp!(t_2, UniqueArray<u8, *const u8>);
        !WasmEngine::SyncCompile(
            GetWasmEngine(),
            isolate,
            enabled_features,
            {
                CompileTimeImports::ctor(t_1.p());
                t_1.live()
            },
            thrower,
            {
                UniqueArray::<u8, *const u8>::base_ctor_T_79_7626b(t_2.p(), {
                    base_UniqueCopyOf_T_189_36b79::<u8>(t_3.p(), data);
                    t_3.live()
                });
                t_2.live()
            },
            basic_string_view::<i8, char_traits_i8>::new(),
            MaybeDirectHandle::<Map>::new(),
        )
        .internal_ToHandle_T_const_282_87837(&raw mut module_object)
    } {
        let error = DirectHandle::<Object>::new_T_669::<JSObject>(ErrorThrower::Reify(thrower));
        let error_msg = Object::ToString_Object_DirectHandle(isolate, error).ToHandleChecked();
        {
            rt::temp!(t_5, unique_ptr_i8_array);
            rt::temp!(t_4, basic_string<i8>);
            <basic_string<i8>>::ctor_0(
                t_4.p(),
                (*{
                    *t_5.p() = String_::ToCString(
                        error_msg.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                        std::ptr::null_mut::<usize>(),
                    );
                    t_5.live()
                })
                .get(),
                rt::zeroed!(allocator<i8>),
            );
            CompilationResult::ForFailure(ret, t_4.live());
        }
        return;
    }
    CompilationResult::ForSuccess(
        ret,
        NativeModule::module(CppGCManaged_Ptr::<NativeModule>::op_arrow(
            &mut rt::scoped(WasmModuleObject::native_module(
                module_object.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            ))
            .0,
        )),
    );
}

#[cfg(feature = "v8_simple_wasm_streaming_fuzzer")]
pub unsafe fn LLVMFuzzerInitialize(argc: *mut i32, argv: *mut *mut *mut i8) -> i32 {
    FuzzerSupport::InitializeFuzzerSupport(argc, argv);
    0
}

#[cfg(feature = "v8_simple_wasm_streaming_fuzzer")]
pub unsafe fn LLVMFuzzerTestOneInput(data: *const u8, size: usize) -> i32 {
    if size < 1 {
        return 0;
    }
    let support = FuzzerSupport::Get();
    let isolate = FuzzerSupport::GetIsolate(support);
    let i_isolate = isolate as *mut Isolate;
    let _isolate_scope = rt::scoped(Isolate_Scope::new(isolate));
    let _handle_scope = rt::scoped(crate::include::v8_local_handle::HandleScope::new(isolate));
    rt::local!(context_scope, Context_Scope);
    Context_Scope::ctor(context_scope, FuzzerSupport::GetContext(support));
    let _context_scope = rt::guard(context_scope);
    // We explicitly enable staged/experimental WebAssembly features here to
    // increase fuzzer coverage. For libfuzzer fuzzers it is not possible that the
    // fuzzer enables the flag by itself.
    EnableExperimentalWasmFeatures(isolate);
    // Limit the maximum module size to avoid OOM.
    FlagValue::<usize>::Set_usize(&raw mut (*v8_flags.p()).wasm_max_module_size, (256 * KB) as usize);
    let enabled_features = WasmEnabledFeatures::FromIsolate(i_isolate);
    let data_vec = base_Vector_d161b::<u8>::new_T_usize(data, size.wrapping_sub(1));
    let config = *data.add(size.wrapping_sub(1));
    rt::local!(streaming_result, CompilationResult);
    CompileStreaming(streaming_result, support, enabled_features, data_vec, config);
    let _streaming_result = rt::guard(streaming_result);
    rt::local!(sync_result, CompilationResult);
    CompileSync(sync_result, i_isolate, enabled_features, data_vec);
    let _sync_result = rt::guard(sync_result);
    if (*streaming_result).failed != (*sync_result).failed {
        let error_msg: *const i8 = if (*streaming_result).failed {
            <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*streaming_result).error_message)
        } else {
            <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*sync_result).error_message)
        };
        V8_Fatal(
            c"Streaming compilation did%s fail, sync compilation did%s. Error message: %s\n".as_ptr(),
            rt::va!(
                if (*streaming_result).failed { rt::EMPTY.as_ptr() } else { c" not".as_ptr() },
                if (*sync_result).failed { rt::EMPTY.as_ptr() } else { c" not".as_ptr() },
                error_msg
            ),
        );
    }
    if !op_eq_i8_char_traits_i8_allocator_i8_string_ref(
        &raw const (*streaming_result).error_message,
        &raw const (*sync_result).error_message,
    ) {
        V8_Fatal(
            c"Error messages differ:\nstreaming: %s\n     sync: %s".as_ptr(),
            rt::va!(
                <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*streaming_result).error_message),
                <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*sync_result).error_message)
            ),
        );
    }
    let _cmp = base_CmpEQImpl_T_T_424_88ed3((*streaming_result).imported_functions, (*sync_result).imported_functions);
    rt::check!(_cmp, V8_Fatal, c"streaming_result.imported_functions == sync_result.imported_functions");
    let _cmp = base_CmpEQImpl_T_T_424_88ed3((*streaming_result).declared_functions, (*sync_result).declared_functions);
    rt::check!(_cmp, V8_Fatal, c"streaming_result.declared_functions == sync_result.declared_functions");
    // We should not leave exceptions behind.
    0
}
