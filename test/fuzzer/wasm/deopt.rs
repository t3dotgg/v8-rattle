// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/fuzzer/wasm/deopt.cc

use crate::copies::lib::__ostream::basic_ostream::{
    op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8, ostream,
};
use crate::imports::{cerr, strcmp};
use crate::include::v8_context::Context_Scope;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_isolate::Isolate_Scope;
use crate::include::v8_local_handle::HandleScope;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::unique_ptr_const_i8_array;
use crate::lib::__ostream::basic_ostream::endl_i8_char_traits_i8;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::{vector_string, vector_variant_i32_string};
use crate::lib::sstream::stringstream;
use crate::lib::string::{basic_string, strstr_i8_ptr_i8_ptr_28cc0};
use crate::lib::string_view::basic_string_view;
use crate::lib::variant::variant_i32_string;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::unique_array::{UniqueArray, UniqueCopyOf_Vector_const_u8};
use crate::src::base::vector::{base_VectorOf_T_256_260ef, base_Vector_d161b};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValue, v8_flags};
use crate::src::handles::handles::{DirectHandle, direct_handle_Smi};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::heap::Heap;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::wasm::fuzzing::random_module_generation::GenerateWasmModuleForDeopt;
use crate::src::wasm::module_compiler::TierUpNowForTesting;
use crate::src::wasm::wasm_engine::{GetWasmEngine, WasmEngine};
use crate::src::wasm::wasm_features::{CompileTimeImports, WasmEnabledFeatures};
use crate::src::wasm::wasm_module::ModuleWireBytes;
use crate::src::wasm::wasm_objects::{WasmExportedFunctionData, WasmInstanceObject, WasmModuleObject};
use crate::src::wasm::wasm_result::ErrorThrower;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::common::wasm::fuzzer_common::{
    CompileReferenceModule, CompileTimeImportsForFuzzing, EnableExperimentalWasmFeatures,
    GenerateTestCase_StdoutStream_ref, ResetTypeCanonicalizer, kDefaultMaxFuzzerExecutedInstructions,
    kMaxFuzzerInputSize,
};
use crate::test_::common::wasm::wasm_module_runner::{CallWasmFunctionForTesting, GetExportedFunction};
use crate::test_::fuzzer::copies::lib::variant::{op_ne_i32_string, visit_Lambda_b4e7};
use crate::test_::fuzzer::copies::src::base::logging::CmpEQImpl_7bf1;
use crate::test_::fuzzer::fuzzer_support::FuzzerSupport;
use rt::offset_of;

pub unsafe fn op_shl(out: *mut ostream, result: *const variant_i32_string) -> *mut ostream {
    visit_Lambda_b4e7(&mut op_shl_Lambda { out }, result);
    out
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct op_shl_Lambda {
    pub out: *mut ostream,
}

impl op_shl_Lambda {
    #[inline]
    pub unsafe fn call_i32_ref(this: *const Self, val: i32) { ostream::op_shl_i32((*this).out, val); }

    #[inline]
    pub unsafe fn call_string_ref(this: *const Self, val: *const basic_string<i8>) {
        op_shl_i8_char_traits_i8_allocator_i8((*this).out, val);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NearHeapLimitCallbackScope {
    pub isolate_: *mut Isolate,
    pub heap_limit_reached_: bool,
    pub initial_limit_: usize,
}

impl rt::Destroy for NearHeapLimitCallbackScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut NearHeapLimitCallbackScope) { NearHeapLimitCallbackScope::dtor(this) }
}

impl NearHeapLimitCallbackScope {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        (*this).isolate_ = isolate;
        (*this).heap_limit_reached_ = false;
        (*this).initial_limit_ = 0;
        Heap::AddNearHeapLimitCallback(Isolate::heap((*this).isolate_), Some(Self::Callback), this as *mut rt::c_void);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Heap::RemoveNearHeapLimitCallback(
            Isolate::heap((*this).isolate_),
            Some(Self::Callback),
            (*this).initial_limit_,
        );
    }

    #[inline]
    pub unsafe fn heap_limit_reached(this: *const Self) -> bool { (*this).heap_limit_reached_ }

    #[inline]
    pub unsafe fn Callback(raw_data: *mut rt::c_void, current_limit: usize, initial_limit: usize) -> usize {
        let data = raw_data as *mut Self;
        (*data).heap_limit_reached_ = true;
        Isolate::TerminateExecution((*data).isolate_);
        (*data).initial_limit_ = initial_limit;
        // Return a slightly raised limit, just to make it to the next
        // interrupt check point, where execution will terminate.
        rt::f64_to_usize(initial_limit as f64 * 1.25)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnterDebuggingScope {
    pub isolate_: *mut Isolate,
}

impl rt::Destroy for EnterDebuggingScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut EnterDebuggingScope) { EnterDebuggingScope::dtor(this) }
}

impl EnterDebuggingScope {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self {
        let this = Self { isolate_: isolate };
        WasmEngine::EnterDebuggingForIsolate(GetWasmEngine(), this.isolate_);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmEngine::LeaveDebuggingForIsolate(GetWasmEngine(), (*this).isolate_); }
}

pub unsafe fn PerformReferenceRun(
    ret: *mut vector_variant_i32_string,
    callees: *const vector_string,
    wire_bytes: ModuleWireBytes,
    enabled_features: WasmEnabledFeatures,
    valid: bool,
    isolate: *mut Isolate,
) {
    let mut results = vector_variant_i32_string::new();
    let _results = rt::guard(&raw mut results);
    rt::local!(eager_compile, FlagScope<bool>);
    FlagScope::<bool>::ctor_FlagValue_bool_ptr(eager_compile, &raw mut (*v8_flags.p()).wasm_lazy_compilation, false);
    let _eager_compile = rt::guard(eager_compile);
    // Reference runs use extra compile settings (like non-determinism detection),
    // which would be removed and replaced with a new liftoff function without
    // these options.
    rt::local!(no_liftoff_code_flushing, FlagScope<bool>);
    FlagScope::<bool>::ctor_FlagValue_bool_ptr(
        no_liftoff_code_flushing,
        &raw mut (*v8_flags.p()).flush_liftoff_code,
        false,
    );
    let _no_liftoff_code_flushing = rt::guard(no_liftoff_code_flushing);
    rt::local!(thrower, ErrorThrower);
    ErrorThrower::ctor(thrower, isolate, c"WasmFuzzerSyncCompileReference".as_ptr());
    let _thrower = rt::guard(thrower);
    let mut max_steps = kDefaultMaxFuzzerExecutedInstructions;
    // We aren't really debugging but this will prevent tier-up and other
    // "dynamic" behavior that we do not want to trigger during reference
    // execution. This also aligns well with the reference compilation compiling
    // with the kForDebugging liftoff option.
    let _debugging_scope = rt::scoped(EnterDebuggingScope::new(isolate));
    let mut module_object = DirectHandle::<WasmModuleObject>::new();
    if !CompileReferenceModule(isolate, wire_bytes.module_bytes(), &raw mut max_steps)
        .internal_ToHandle_T_const_282_87837(&raw mut module_object)
    {
        *ret = vector_variant_i32_string::new();
        return;
    }
    ErrorThrower::Reset(thrower);
    rt::check!(!Isolate::has_exception(isolate), V8_Fatal, c"!isolate->has_exception()");
    let mut instance = DirectHandle::<WasmInstanceObject>::new();
    if !WasmEngine::SyncInstantiate(
        GetWasmEngine(),
        isolate,
        thrower,
        module_object,
        MaybeDirectHandle::<JSReceiver>::new(),
        MaybeDirectHandle::<Map>::new(),
    )
    .internal_ToHandle_T_const_282_87837(&raw mut instance)
    {
        rt::check!(ErrorThrower::error(thrower), V8_Fatal, c"thrower.error()");
        // The only reason to fail the second instantiation should be OOM. This can
        // happen e.g. for memories with a very big initial size especially on 32
        // bit platforms.
        rt::check!(
            !strstr_i8_ptr_i8_ptr_28cc0(ErrorThrower::error_msg(thrower), c"Out of memory".as_ptr()).is_null(),
            V8_Fatal,
            c"strstr(thrower.error_msg(), \"Out of memory\")"
        );
        *ret = vector_variant_i32_string::new();
        return;
    }
    rt::local!(near_heap_limit, NearHeapLimitCallbackScope);
    NearHeapLimitCallbackScope::ctor(near_heap_limit, isolate);
    let _near_heap_limit = rt::guard(near_heap_limit);
    let mut i: u32 = 0;
    while (i as usize) < vector_string::size(callees) {
        {
            // Before execution, there should be no dangling nondeterminism registered
            // on the engine.
            let mut arguments: [DirectHandle<Object>; 1] =
                [DirectHandle::<Object>::new_T_669::<Smi>(direct_handle_Smi(Smi::FromInt(i as i32), isolate))];
            let mut exception = unique_ptr_const_i8_array::__Cr_new_435_25e41();
            let _exception = rt::guard(&raw mut exception);
            let mut result = CallWasmFunctionForTesting(
                isolate,
                instance,
                c"main".as_ptr(),
                base_VectorOf_T_256_260ef::<DirectHandle<Object>, 1>(&raw mut arguments)
                    .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
                &raw mut exception,
            );
            // If there is nondeterminism, we cannot guarantee the behavior of the test
            // module, and in particular it may not terminate.
            if WasmEngine::clear_nondeterminism() {
                break;
            }
            // Reached max steps, do not try to execute the test module as it might
            // never terminate.
            if max_steps < 0 {
                break;
            }
            // Similar to max steps reached, also discard modules that need too much
            // memory.
            if NearHeapLimitCallbackScope::heap_limit_reached(near_heap_limit) {
                Isolate::CancelTerminateExecution(isolate);
                break;
            }
            if exception.__Cr_to_bool_const_f345d() {
                Isolate::CancelTerminateExecution(isolate);
                if strcmp(exception.get(), c"RangeError: Maximum call stack size exceeded".as_ptr()) == 0 {
                    // There was a stack overflow, which may happen nondeterministically. We
                    // cannot guarantee the behavior of the test module, and in particular
                    // it may not terminate.
                    break;
                }
                vector_variant_i32_string::emplace_back_const_i8_ptr(&raw mut results, &mut exception.get());
            } else {
                vector_variant_i32_string::__Cr_emplace_back_i32_ref_i32_ref_1091_d6ec2(
                    &raw mut results,
                    &raw mut result,
                );
            }
        }
        i = i.wrapping_add(1);
    }
    ErrorThrower::Reset(thrower);
    Isolate::clear_exception(isolate);
    *ret = vector_variant_i32_string::__Cr_new_T_8c437(&raw mut results);
}

pub unsafe fn ConfigureFlags(isolate: *mut crate::include::v8_isolate::Isolate) {
    if ConfigureFlags_config_guard.begin() {
        _ = ConfigureFlags_FlagConfiguration::new(isolate);
        ConfigureFlags_config_guard.end();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConfigureFlags_FlagConfiguration {
    pub _empty: u8,
}

impl ConfigureFlags_FlagConfiguration {
    #[inline]
    pub unsafe fn new(isolate: *mut crate::include::v8_isolate::Isolate) -> Self {
        let this = Self { _empty: 0 };
        // Disable the NativeModule cache. Different fuzzer iterations should not
        // interact with each other. Rerunning a fuzzer input (e.g. with
        // libfuzzer's "-runs=x" argument) should repeatedly test deoptimizations.
        // When caching the optimized code, only the first run will execute any
        // deopts.
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).wasm_native_module_cache, false);
        // We switch it to synchronous mode to avoid the nondeterminism of
        // background jobs finishing at random times.
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).wasm_sync_tier_up, true);
        // Enable the experimental features we want to fuzz. (Note that
        // EnableExperimentalWasmFeatures only enables pre-staged and staged
        // features.)
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).wasm_deopt, true);
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).wasm_inlining_call_indirect, true);
        // Make inlining more aggressive.
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).wasm_inlining_ignore_call_counts, true);
        FlagValue::<usize>::Set_usize(
            &raw mut (*v8_flags.p()).wasm_inlining_budget,
            (*v8_flags.p()).wasm_inlining_budget.to_usize().wrapping_mul(5),
        );
        FlagValue::<usize>::Set_usize(
            &raw mut (*v8_flags.p()).wasm_inlining_max_size,
            (*v8_flags.p()).wasm_inlining_max_size.to_usize().wrapping_mul(5),
        );
        FlagValue::<usize>::Set_usize(
            &raw mut (*v8_flags.p()).wasm_inlining_factor,
            (*v8_flags.p()).wasm_inlining_factor.to_usize().wrapping_mul(5),
        );
        // Allow mixed old and new EH instructions in the same module for fuzzing,
        // to help us test the interaction between the two EH proposals without
        // requiring multiple modules.
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).wasm_allow_mixed_eh_for_testing, true);
        // Enable other staged or experimental features and enforce flag
        // implications.
        EnableExperimentalWasmFeatures(isolate);
        this
    }
}

pub static ConfigureFlags_config_guard: rt::StaticGuard = rt::StaticGuard::new();

pub unsafe fn FuzzIt(data: base_Vector_d161b<u8>) -> i32 {
    let support = FuzzerSupport::Get();
    let isolate = FuzzerSupport::GetIsolate(support);
    // Strictly enforce the input size limit as in fuzzer-common.h.
    if data.size() > kMaxFuzzerInputSize as usize {
        return 0;
    }
    let i_isolate = isolate as *mut Isolate;
    let _isolate_scope = rt::scoped(Isolate_Scope::new(isolate));
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    rt::local!(context_scope, Context_Scope);
    Context_Scope::ctor(context_scope, FuzzerSupport::GetContext(support));
    let _context_scope = rt::guard(context_scope);
    ConfigureFlags(isolate);
    rt::local!(try_catch, TryCatch);
    TryCatch::ctor(try_catch, isolate);
    let _try_catch = rt::guard(try_catch);
    rt::local!(allocator, AccountingAllocator);
    AccountingAllocator::ctor(allocator);
    let _allocator = rt::guard(allocator);
    rt::local!(zone, Zone);
    Zone::ctor(zone, allocator, c"FuzzIt".as_ptr());
    let _zone = rt::guard(zone);
    // Clear recursive groups: The fuzzer creates random types in every run. These
    // are saved as recursive groups as part of the type canonicalizer, but types
    // from previous runs just waste memory.
    ResetTypeCanonicalizer(isolate);
    let mut callees = vector_string::new();
    let _callees = rt::guard(&raw mut callees);
    let mut inlinees = vector_string::new();
    let _inlinees = rt::guard(&raw mut inlinees);
    let buffer = GenerateWasmModuleForDeopt(zone, data, &raw mut callees, &raw mut inlinees).to_Vector_const_u8_u8();
    let wire_bytes = ModuleWireBytes::new_u8_ptr(buffer.begin(), buffer.end());
    let enabled_features = WasmEnabledFeatures::FromIsolate(i_isolate);
    let valid: bool = {
        rt::temp!(t_1, CompileTimeImports);
        WasmEngine::SyncValidate(
            GetWasmEngine(),
            i_isolate,
            enabled_features,
            {
                CompileTimeImportsForFuzzing(t_1.p());
                t_1.live()
            },
            buffer,
        )
    };
    // Choose whether to optimize the main function or the outermost callee.
    // As the main function has a fixed signature, it doesn't provide great
    // coverage to always optimize and deopt the main function. Instead by
    // optimizing an inner wasm function, there can be a large amount of
    // parameters and returns with all kinds of types.
    let optimize_main_function = vector_string::empty(&raw const inlinees) || data.empty() || (*data.back() & 1) == 0;
    let assert_types = !data.empty() && (*data.back() & 2) != 0;
    rt::local!(assert_types_scope, FlagScope<bool>);
    FlagScope::<bool>::ctor_FlagValue_bool_ptr(
        assert_types_scope,
        &raw mut (*v8_flags.p()).wasm_assert_types,
        assert_types,
    );
    let _assert_types_scope = rt::guard(assert_types_scope);
    if (*v8_flags.p()).wasm_fuzzer_gen_test.to_bool() {
        rt::local!(os, StdoutStream);
        StdoutStream::ctor(os);
        let _os = rt::guard(os);
        rt::local!(flags, stringstream);
        stringstream::ctor(flags);
        let _flags = rt::guard(flags);
        ostream::op_shl_usize(op_shl_char_traits_i8_i8_ptr(ostream::op_shl_usize(op_shl_char_traits_i8_i8_ptr(ostream::op_shl_usize(op_shl_char_traits_i8_i8_ptr((flags as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream, c" --allow-natives-syntax --wasm-deopt --wasm-inlining-ignore-call-counts --wasm-sync-tier-up --wasm-inlining-budget=".as_ptr()), (*v8_flags.p()).wasm_inlining_budget.to_usize()), c" --wasm-inlining-max-size=".as_ptr()), (*v8_flags.p()).wasm_inlining_max_size.to_usize()), c" --wasm-inlining-factor=".as_ptr()), (*v8_flags.p()).wasm_inlining_factor.to_usize());
        // The deopt fuzzer generates a different call sequence.
        let emit_call_main = false;
        {
            rt::temp!(t_2, basic_string<i8>);
            stringstream::str__const(t_2.p(), flags);
            GenerateTestCase_StdoutStream_ref(
                os,
                i_isolate,
                wire_bytes,
                valid,
                emit_call_main,
                <basic_string<i8>>::to_string_view(t_2.live()),
            );
        }
        // Emit helper.
        op_shl_char_traits_i8_i8_ptr(os as *mut ostream, c"let maybeThrows = (fct, ...args) => {\n  try {\n    print(fct(...args));\n  } catch (e) {\n    print(`caught ${e}`);\n  }\n};\n\n".as_ptr());
        // Emit calls for the different call target indices each followed by an
        // explicit tier-up.
        rt::local!(fct, basic_string<i8>);
        <basic_string<i8>>::ctor_0(fct, c"instance.exports.".as_ptr(), rt::zeroed!(allocator<i8>));
        let _fct = rt::guard(fct);
        {
            rt::temp!(t_3, basic_string<i8>);
            if optimize_main_function {
                <basic_string<i8>>::ctor_0(t_3.p(), c"main".as_ptr(), rt::zeroed!(allocator<i8>));
            } else {
                <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_3.p(), vector_string::back(&raw mut inlinees));
            }
            <basic_string<i8>>::append_string_ref(fct, t_3.live());
        }
        let mut i: usize = 0;
        while i < vector_string::size(&raw const callees) {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_usize(
                            op_shl_char_traits_i8_i8_ptr(
                                os as *mut ostream,
                                c"maybeThrows(instance.exports.main, ".as_ptr(),
                            ),
                            i,
                        ),
                        c");\n%WasmTierUpFunction(".as_ptr(),
                    ),
                    fct,
                ),
                c");\n".as_ptr(),
            );
            i += 1;
        }
        ostream::flush(os as *mut ostream);
    }
    rt::local!(thrower, ErrorThrower);
    ErrorThrower::ctor(thrower, i_isolate, c"WasmFuzzerSyncCompile".as_ptr());
    let _thrower = rt::guard(thrower);
    let compiled: MaybeDirectHandle<WasmModuleObject> = {
        rt::temp!(t_4, CompileTimeImports);
        rt::temp!(t_6, UniqueArray<u8>);
        rt::temp!(t_5, UniqueArray<u8, *const u8>);
        WasmEngine::SyncCompile(
            GetWasmEngine(),
            i_isolate,
            enabled_features,
            {
                CompileTimeImportsForFuzzing(t_4.p());
                t_4.live()
            },
            thrower,
            {
                UniqueArray::<u8, *const u8>::base_ctor_T_79_7626b(t_5.p(), {
                    UniqueCopyOf_Vector_const_u8(t_6.p(), buffer);
                    t_6.live()
                });
                t_5.live()
            },
            basic_string_view::<i8, char_traits_i8>::new(),
            MaybeDirectHandle::<Map>::new(),
        )
    };
    if !valid {
        V8_Fatal(
            c"Generated module should validate, but got: %s\n".as_ptr(),
            rt::va!(ErrorThrower::error_msg(thrower)),
        );
    }
    rt::local!(reference_results, vector_variant_i32_string);
    PerformReferenceRun(reference_results, &raw const callees, wire_bytes, enabled_features, valid, i_isolate);
    let _reference_results = rt::guard(reference_results);
    if vector_variant_i32_string::size(reference_results) < 2 {
        // If the first run already included non-determinism or aborted before
        // executing at least 2 callees (e.g. due to reaching max steps or stack
        // overflow), there isn't any value in compiling it as we need at least 2
        // callees to trigger a deopt.
        // Return -1 to not add this case to the corpus.
        return -1;
    }
    let module_object = compiled.ToHandleChecked();
    let mut instance = DirectHandle::<WasmInstanceObject>::new();
    if !WasmEngine::SyncInstantiate(
        GetWasmEngine(),
        i_isolate,
        thrower,
        module_object,
        MaybeDirectHandle::<JSReceiver>::new(),
        MaybeDirectHandle::<Map>::new(),
    )
    .internal_ToHandle_T_const_282_87837(&raw mut instance)
    {
        // The only reason to fail the second instantiation should be OOM. This can
        // happen e.g. for memories with a very big initial size especially on 32
        // bit platforms.
        if !strstr_i8_ptr_i8_ptr_28cc0(ErrorThrower::error_msg(thrower), c"Out of memory".as_ptr()).is_null() {
            // Return -1 to not add this case to the corpus.
            return -1;
        }
        V8_Fatal(c"Second instantiation failed unexpectedly: %s".as_ptr(), rt::va!(ErrorThrower::error_msg(thrower)));
    }
    let main_function = GetExportedFunction(i_isolate, instance, c"main".as_ptr()).ToHandleChecked();
    let mut function_to_optimize =
        WasmExportedFunctionData::function_index(
            SharedFunctionInfo::wasm_exported_function_data(
                JSFunction::shared(
                    main_function.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSFunction
                )
                .op_arrow(),
            )
            .op_arrow(),
        );
    if !optimize_main_function {
        function_to_optimize = function_to_optimize.wrapping_sub(1);
    }
    let deopt_count_begin = WasmEngine::GetDeoptsExecutedCount(GetWasmEngine());
    let mut deopt_count_previous_iteration = deopt_count_begin;
    let num_callees = vector_variant_i32_string::size(reference_results);
    let mut i: u32 = 0;
    while (i as usize) < num_callees {
        {
            let mut arguments: [DirectHandle<Object>; 1] =
                [DirectHandle::<Object>::new_T_669::<Smi>(direct_handle_Smi(Smi::FromInt(i as i32), i_isolate))];
            let mut exception = unique_ptr_const_i8_array::__Cr_new_435_25e41();
            let _exception = rt::guard(&raw mut exception);
            let mut result_value = CallWasmFunctionForTesting(
                i_isolate,
                instance,
                c"main".as_ptr(),
                base_VectorOf_T_256_260ef::<DirectHandle<Object>, 1>(&raw mut arguments)
                    .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
                &raw mut exception,
            );
            // Also the second run can hit nondeterminism which was not hit before (when
            // growing memory). In that case, do not compare results.
            // TODO(384781857): Due to nondeterminism, the second run could even not
            // terminate. If this happens often enough we should do something about
            // this.
            if WasmEngine::clear_nondeterminism() {
                return -1;
            }
            let mut actual_result = variant_i32_string::new_i32_0();
            let _actual_result = rt::guard(&raw mut actual_result);
            if exception.__Cr_to_bool_const_f345d() {
                variant_i32_string::op_assign_const_i8_ptr_0_string_1_0(&raw mut actual_result, exception.get());
            } else {
                variant_i32_string::op_assign_i32_ref_0_i32_0_0(&raw mut actual_result, &raw mut result_value);
            }
            if op_ne_i32_string(
                &raw const actual_result,
                vector_variant_i32_string::op_index(reference_results, i as usize),
            ) {
                ostream::__Cr_op_shl_fn_54236(
                    op_shl(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl(
                                op_shl_char_traits_i8_i8_ptr(
                                    op_shl_i8_char_traits_i8_allocator_i8(
                                        op_shl_char_traits_i8_i8_ptr(
                                            cerr.p(),
                                            c"Different results vs. reference run for callee ".as_ptr(),
                                        ),
                                        vector_string::op_index(&raw mut callees, i as usize),
                                    ),
                                    c": \nReference: ".as_ptr(),
                                ),
                                vector_variant_i32_string::op_index(reference_results, i as usize),
                            ),
                            c"\nActual: ".as_ptr(),
                        ),
                        &raw const actual_result,
                    ),
                    Some(endl_i8_char_traits_i8),
                );
                let _cmp = CmpEQImpl_7bf1(
                    &raw const actual_result,
                    vector_variant_i32_string::op_index(reference_results, i as usize),
                );
                rt::check!(_cmp, V8_Fatal, c"actual_result == reference_results[i]");
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            let deopt_count = WasmEngine::GetDeoptsExecutedCount(GetWasmEngine());
            if i != 0 && deopt_count == deopt_count_previous_iteration {
                // No deopt triggered. Skip the rest of the run as it won't provide
                // meaningful coverage for the deoptimizer.
                // Return -1 to prevent adding this case to the corpus if not a single
                // deopt was executed.
                return if deopt_count == deopt_count_begin { -1 } else { 0 };
            }
            deopt_count_previous_iteration = deopt_count;
            TierUpNowForTesting(
                i_isolate,
                WasmInstanceObject::trusted_data(
                    instance.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    IsolateForSandbox::new_Isolate(i_isolate),
                ),
                function_to_optimize,
            );
        }
        i = i.wrapping_add(1);
    }
    0
}

#[cfg(feature = "v8_simple_wasm_deopt_fuzzer")]
pub unsafe fn LLVMFuzzerInitialize(argc: *mut i32, argv: *mut *mut *mut i8) -> i32 {
    // shared_heap and shared_strings are needed for
    // shared-everything-threads fuzzing.
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).shared_heap, true);
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).shared_strings, true);
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).wasm_shared, true);
    FuzzerSupport::InitializeFuzzerSupport(argc, argv);
    0
}

#[cfg(feature = "v8_simple_wasm_deopt_fuzzer")]
pub unsafe fn LLVMFuzzerTestOneInput(data: *const u8, size: usize) -> i32 {
    FuzzIt(base_Vector_d161b::<u8>::new_T_usize(data, size))
}
