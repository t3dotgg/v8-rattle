// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/fuzzer/wasm/deopt.cc

use crate::imports::{cerr, strcmp};
use crate::include::v8_isolate;
use crate::include::v8_context::ContextScope;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_isolate::IsolateScope;
use crate::include::v8_local_handle::HandleScope;
use crate::lib::memory::{UniquePtrArray_2, allocator};
use crate::lib::ostream::{ostream, print_str, print_string};
use crate::lib::sstream::stringstream;
use crate::lib::string::{string, strstr_str};
use crate::lib::string_view::string_view;
use crate::lib::type_traits::CallWithAlt;
use crate::lib::variant::VariantI8I32;
use crate::lib::vector::vector;
use crate::src::base::logging::{check, check_2, fatal, unreachable, v8_fatal};
use crate::src::base::unique_array::{UniqueArray, unique_copy_of};
use crate::src::base::vector::{ConstVector, vector_of_array_ref};
use crate::src::copies::lib::ostream::endl;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValue, V8_FLAGS};
use crate::src::handles::handles::{DirectHandle, direct_handle_tagged};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::heap::Heap;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::TaggedSmi;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::wasm::fuzzing::random_module_generation::generate_wasm_module_for_deopt;
use crate::src::wasm::module_compiler::tier_up_now_for_testing;
use crate::src::wasm::wasm_engine::{WasmEngine, get_wasm_engine};
use crate::src::wasm::wasm_features::{CompileTimeImports, WasmEnabledFeatures};
use crate::src::wasm::wasm_module::ModuleWireBytes;
use crate::src::wasm::wasm_objects::{WasmExportedFunctionData, WasmInstanceObject, WasmModuleObject};
use crate::src::wasm::wasm_result::ErrorThrower;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::common::wasm::fuzzer_common::{
    DEFAULT_MAX_FUZZER_EXECUTED_INSTRUCTIONS, MAX_FUZZER_INPUT_SIZE, compile_reference_module,
    compile_time_imports_for_fuzzing, enable_experimental_wasm_features, generate_test_case_stdout_stream,
    reset_type_canonicalizer,
};
use crate::test_::common::wasm::wasm_module_runner::{call_wasm_function_for_testing, get_exported_function};
use crate::test_::fuzzer::copies::lib::variant::{ne, visit};
use crate::test_::fuzzer::copies::src::base::logging::cmp_eq_impl;
use crate::test_::fuzzer::fuzzer_support::FuzzerSupport;
use rt::offset_of;

pub unsafe fn print_i32(out: *mut ostream, result: *const VariantI8I32) -> *mut ostream {
    visit(&mut PrintI32Closure { out }, result);
    out
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrintI32Closure {
    pub out: *mut ostream,
}

impl PrintI32Closure {
    #[inline]
    pub unsafe fn call_i32(this: *const Self, val: i32) { ostream::shl_i32((*this).out, val); }

    #[inline]
    pub unsafe fn call_string(this: *const Self, val: *const string) { print_string((*this).out, val); }
}

rt::forward!(PrintI32Closure as CallWithAlt<i32, *const i32, 0, (), 0, 0>: call(this: *const Self, val: i32) = Self::call_i32);
rt::forward!(PrintI32Closure as CallWithAlt<*const string, *const string, 0, (), 0, 0>: call(this: *const Self, val: *const string) = Self::call_string);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NearHeapLimitCallbackScope {
    pub isolate: *mut Isolate,
    pub heap_limit_reached: bool,
    pub initial_limit: usize,
}

impl NearHeapLimitCallbackScope {
    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate) {
        (*this).isolate = isolate;
        (*this).heap_limit_reached = false;
        (*this).initial_limit = 0;
        Heap::add_near_heap_limit_callback(
            Isolate::heap_mut((*this).isolate),
            Some(Self::callback),
            this as *mut rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Heap::remove_near_heap_limit_callback(
            Isolate::heap_mut((*this).isolate),
            Some(Self::callback),
            (*this).initial_limit,
        );
    }

    #[inline]
    pub unsafe fn heap_limit_reached(this: *const Self) -> bool { (*this).heap_limit_reached }

    #[inline]
    pub unsafe fn callback(raw_data: *mut rt::c_void, current_limit: usize, initial_limit: usize) -> usize {
        let data = raw_data as *mut Self;
        (*data).heap_limit_reached = true;
        Isolate::terminate_execution((*data).isolate);
        (*data).initial_limit = initial_limit;
        // Return a slightly raised limit, just to make it to the next
        // interrupt check point, where execution will terminate.
        rt::f64_to_usize(initial_limit as f64 * 1.25)
    }
}

impl rt::Destroy for NearHeapLimitCallbackScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut NearHeapLimitCallbackScope) { NearHeapLimitCallbackScope::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnterDebuggingScope {
    pub isolate: *mut Isolate,
}

impl EnterDebuggingScope {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self {
        let this = Self { isolate };
        WasmEngine::enter_debugging_for_isolate(get_wasm_engine(), this.isolate);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WasmEngine::leave_debugging_for_isolate(get_wasm_engine(), (*this).isolate);
    }
}

impl rt::Destroy for EnterDebuggingScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut EnterDebuggingScope) { EnterDebuggingScope::destroy(this) }
}

pub unsafe fn perform_reference_run(
    ret: *mut vector<VariantI8I32, allocator<VariantI8I32>>,
    callees: *const vector<string, allocator<string>>,
    wire_bytes: ModuleWireBytes,
    enabled_features: WasmEnabledFeatures,
    valid: bool,
    isolate: *mut Isolate,
) {
    rt::scoped!(vector<VariantI8I32, allocator<VariantI8I32>>, results = vector::<VariantI8I32, allocator<VariantI8I32>>::new());
    rt::object!(eager_compile = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).wasm_lazy_compilation, false));
    // Reference runs use extra compile settings (like non-determinism detection),
    // which would be removed and replaced with a new liftoff function without
    // these options.
    rt::object!(
        no_liftoff_code_flushing = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).flush_liftoff_code, false)
    );
    rt::scoped!(ErrorThrower, thrower = ErrorThrower::new(isolate, c"WasmFuzzerSyncCompileReference".as_ptr()));
    let mut max_steps = DEFAULT_MAX_FUZZER_EXECUTED_INSTRUCTIONS;
    // We aren't really debugging but this will prevent tier-up and other
    // "dynamic" behavior that we do not want to trigger during reference
    // execution. This also aligns well with the reference compilation compiling
    // with the ForDebugging liftoff option.
    let _debugging_scope = rt::scoped(EnterDebuggingScope::new(isolate));
    let mut module_object = DirectHandle::<WasmModuleObject>::new();
    if !compile_reference_module(isolate, wire_bytes.module_bytes(), &raw mut max_steps)
        .to_handle(&raw mut module_object)
    {
        *ret = vector::<VariantI8I32, allocator<VariantI8I32>>::new();
        return;
    }
    ErrorThrower::reset(&raw mut thrower);
    check!(!Isolate::has_exception(isolate), c"!isolate->has_exception()");
    let mut instance = DirectHandle::<WasmInstanceObject>::new();
    if !WasmEngine::sync_instantiate(
        get_wasm_engine(),
        isolate,
        &raw mut thrower,
        module_object,
        MaybeDirectHandle::<JSReceiver>::new(),
        MaybeDirectHandle::<Map>::new(),
    )
    .to_handle(&raw mut instance)
    {
        check!(ErrorThrower::error(&raw const thrower), c"thrower.error()");
        // The only reason to fail the second instantiation should be OOM. This can
        // happen e.g. for memories with a very big initial size especially on 32
        // bit platforms.
        check_2!(
            strstr_str(ErrorThrower::error_msg(&raw mut thrower), c"Out of memory".as_ptr()),
            c"strstr(thrower.error_msg(), \"Out of memory\")"
        );
        *ret = vector::<VariantI8I32, allocator<VariantI8I32>>::new();
        return;
    }
    rt::object!(near_heap_limit = NearHeapLimitCallbackScope::construct(isolate));
    let mut i: u32 = 0;
    while (i as usize) < vector::<string, allocator<string>>::size(callees) {
        {
            // Before execution, there should be no dangling nondeterminism registered
            // on the engine.
            let mut arguments: [DirectHandle<Object>; 1] = [DirectHandle::<Object>::from_direct_handle_smi(
                direct_handle_tagged::<TaggedSmi, Smi>(Smi::from_int(i as i32), isolate),
            )];
            rt::scoped!(UniquePtrArray_2<[i8; 0], *const i8>, exception = UniquePtrArray_2::<[i8; 0], *const i8>::new());
            let mut result = call_wasm_function_for_testing(
                isolate,
                instance,
                c"main".as_ptr(),
                vector_of_array_ref::<DirectHandle<Object>, 1>(&raw mut arguments).to_object_direct_handle_vector(),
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
                Isolate::cancel_terminate_execution(isolate);
                break;
            }
            if exception.to_bool() {
                Isolate::cancel_terminate_execution(isolate);
                if strcmp(exception.get(), c"RangeError: Maximum call stack size exceeded".as_ptr()) == 0 {
                    // There was a stack overflow, which may happen nondeterministically. We
                    // cannot guarantee the behavior of the test module, and in particular
                    // it may not terminate.
                    break;
                }
                vector::<VariantI8I32, allocator<VariantI8I32>>::emplace_back_17::<*const i8, *const i8, string, 1>(
                    &raw mut results,
                    &mut exception.get(),
                );
            } else {
                vector::<VariantI8I32, allocator<VariantI8I32>>::emplace_back_17::<i32, *mut i32, i32, 0>(
                    &raw mut results,
                    &raw mut result,
                );
            }
        }
        i = i.wrapping_add(1);
    }
    ErrorThrower::reset(&raw mut thrower);
    Isolate::clear_exception(isolate);
    *ret = vector::<VariantI8I32, allocator<VariantI8I32>>::new_move(&raw mut results);
}

pub unsafe fn configure_flags(isolate: *mut v8_isolate::Isolate) {
    if CONFIGURE_FLAGS_CONFIG_GUARD.begin() {
        _ = FlagConfiguration::new(isolate);
        CONFIGURE_FLAGS_CONFIG_GUARD.end();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagConfiguration {
    pub _empty: u8,
}

impl FlagConfiguration {
    #[inline]
    pub unsafe fn new(isolate: *mut v8_isolate::Isolate) -> Self {
        let this = Self { _empty: 0 };
        // Disable the NativeModule cache. Different fuzzer iterations should not
        // interact with each other. Rerunning a fuzzer input (e.g. with
        // libfuzzer's "-runs=x" argument) should repeatedly test deoptimizations.
        // When caching the optimized code, only the first run will execute any
        // deopts.
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).wasm_native_module_cache, false);
        // We switch it to synchronous mode to avoid the nondeterminism of
        // background jobs finishing at random times.
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).wasm_sync_tier_up, true);
        // Enable the experimental features we want to fuzz. (Note that
        // EnableExperimentalWasmFeatures only enables pre-staged and staged
        // features.)
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).wasm_deopt, true);
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).wasm_inlining_call_indirect, true);
        // Make inlining more aggressive.
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).wasm_inlining_ignore_call_counts, true);
        FlagValue::<usize>::set(
            &raw mut (*V8_FLAGS.p()).wasm_inlining_budget,
            V8_FLAGS.wasm_inlining_budget.to_usize().wrapping_mul(5),
        );
        FlagValue::<usize>::set(
            &raw mut (*V8_FLAGS.p()).wasm_inlining_max_size,
            V8_FLAGS.wasm_inlining_max_size.to_usize().wrapping_mul(5),
        );
        FlagValue::<usize>::set(
            &raw mut (*V8_FLAGS.p()).wasm_inlining_factor,
            V8_FLAGS.wasm_inlining_factor.to_usize().wrapping_mul(5),
        );
        // Allow mixed old and new EH instructions in the same module for fuzzing,
        // to help us test the interaction between the two EH proposals without
        // requiring multiple modules.
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).wasm_allow_mixed_eh_for_testing, true);
        // Enable other staged or experimental features and enforce flag
        // implications.
        enable_experimental_wasm_features(isolate);
        this
    }
}

pub static CONFIGURE_FLAGS_CONFIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub unsafe fn fuzz_it(data: ConstVector<u8>) -> i32 {
    let support = FuzzerSupport::get();
    let isolate = FuzzerSupport::get_isolate(support);
    // Strictly enforce the input size limit as in fuzzer-common.h.
    if data.size() > MAX_FUZZER_INPUT_SIZE as usize {
        return 0;
    }
    let i_isolate = isolate as *mut Isolate;
    let _isolate_scope = rt::scoped(IsolateScope::new(isolate));
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    rt::object!(context_scope = ContextScope::construct(FuzzerSupport::get_context(support)));
    configure_flags(isolate);
    rt::object!(try_catch = TryCatch::construct(isolate));
    rt::object!(allocator = AccountingAllocator::construct());
    rt::object!(zone = Zone::construct(allocator, c"FuzzIt".as_ptr()));
    // Clear recursive groups: The fuzzer creates random types in every run. These
    // are saved as recursive groups as part of the type canonicalizer, but types
    // from previous runs just waste memory.
    reset_type_canonicalizer(isolate);
    rt::scoped!(vector<string, allocator<string>>, callees = vector::<string, allocator<string>>::new());
    rt::scoped!(vector<string, allocator<string>>, inlinees = vector::<string, allocator<string>>::new());
    let buffer = generate_wasm_module_for_deopt(zone, data, &raw mut callees, &raw mut inlinees).to_u8_vector();
    let wire_bytes = ModuleWireBytes::with_start(buffer.begin(), buffer.end());
    let enabled_features = WasmEnabledFeatures::from_isolate(i_isolate);
    let valid: bool = {
        rt::temp!(t, CompileTimeImports);
        WasmEngine::sync_validate(
            get_wasm_engine(),
            i_isolate,
            enabled_features,
            {
                compile_time_imports_for_fuzzing(t.p());
                t.live()
            },
            buffer,
        )
    };
    // Choose whether to optimize the main function or the outermost callee.
    // As the main function has a fixed signature, it doesn't provide great
    // coverage to always optimize and deopt the main function. Instead by
    // optimizing an inner wasm function, there can be a large amount of
    // parameters and returns with all kinds of types.
    let optimize_main_function =
        vector::<string, allocator<string>>::empty(&raw const inlinees) || data.empty() || (*data.back() & 1) == 0;
    let assert_types = !data.empty() && (*data.back() & 2) != 0;
    rt::object!(
        assert_types_scope = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).wasm_assert_types, assert_types)
    );
    if V8_FLAGS.wasm_fuzzer_gen_test.to_bool() {
        rt::object!(os = StdoutStream::construct());
        rt::object!(flags = stringstream::construct());
        ostream::shl_usize(print_str(ostream::shl_usize(print_str(ostream::shl_usize(print_str((flags as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream, c" --allow-natives-syntax --wasm-deopt --wasm-inlining-ignore-call-counts --wasm-sync-tier-up --wasm-inlining-budget=".as_ptr()), V8_FLAGS.wasm_inlining_budget.to_usize()), c" --wasm-inlining-max-size=".as_ptr()), V8_FLAGS.wasm_inlining_max_size.to_usize()), c" --wasm-inlining-factor=".as_ptr()), V8_FLAGS.wasm_inlining_factor.to_usize());
        // The deopt fuzzer generates a different call sequence.
        let emit_call_main = false;
        {
            rt::temp!(t, string);
            stringstream::str(t.p(), flags);
            generate_test_case_stdout_stream(
                os,
                i_isolate,
                wire_bytes,
                valid,
                emit_call_main,
                string::to_string_view(t.live()),
            );
        }
        // Emit helper.
        print_str(os as *mut ostream, c"let maybeThrows = (fct, ...args) => {\n  try {\n    print(fct(...args));\n  } catch (e) {\n    print(`caught ${e}`);\n  }\n};\n\n".as_ptr());
        // Emit calls for the different call target indices each followed by an
        // explicit tier-up.
        rt::scoped!(string, fct = string::with_s(c"instance.exports.".as_ptr(), rt::zeroed!(allocator<i8>)));
        string::append(
            &raw mut fct,
            &rt::scoped(if optimize_main_function {
                string::with_s(c"main".as_ptr(), rt::zeroed!(allocator<i8>))
            } else {
                string::new_copy(vector::<string, allocator<string>>::back_mut(&raw mut inlinees))
            })
            .0,
        );
        let mut i: usize = 0;
        while i < vector::<string, allocator<string>>::size(&raw const callees) {
            print_str(
                print_string(
                    print_str(
                        ostream::shl_usize(
                            print_str(os as *mut ostream, c"maybeThrows(instance.exports.main, ".as_ptr()),
                            i,
                        ),
                        c");\n%WasmTierUpFunction(".as_ptr(),
                    ),
                    &raw const fct,
                ),
                c");\n".as_ptr(),
            );
            i += 1;
        }
        ostream::flush(os as *mut ostream);
    }
    rt::scoped!(ErrorThrower, thrower = ErrorThrower::new(i_isolate, c"WasmFuzzerSyncCompile".as_ptr()));
    let compiled: MaybeDirectHandle<WasmModuleObject> = {
        rt::temp!(t, CompileTimeImports);
        rt::temp!(t_2, UniqueArray<u8>);
        rt::temp!(t_3, UniqueArray<u8, *const u8>);
        WasmEngine::sync_compile(
            get_wasm_engine(),
            i_isolate,
            enabled_features,
            {
                compile_time_imports_for_fuzzing(t.p());
                t.live()
            },
            &raw mut thrower,
            {
                UniqueArray::<u8, *const u8>::construct_2(t_3.p(), {
                    unique_copy_of::<u8, ConstVector<u8>, ConstVector<u8>>(t_2.p(), buffer);
                    t_2.live()
                });
                t_3.live()
            },
            string_view::new(),
            MaybeDirectHandle::<Map>::new(),
        )
    };
    if !valid {
        fatal!(c"Generated module should validate, but got: %s\n".as_ptr(), ErrorThrower::error_msg(&raw mut thrower));
    }
    rt::object!(vector<VariantI8I32, allocator<VariantI8I32>>, reference_results = perform_reference_run(&raw const callees, wire_bytes, enabled_features, valid, i_isolate));
    if vector::<VariantI8I32, allocator<VariantI8I32>>::size(reference_results) < 2 {
        // If the first run already included non-determinism or aborted before
        // executing at least 2 callees (e.g. due to reaching max steps or stack
        // overflow), there isn't any value in compiling it as we need at least 2
        // callees to trigger a deopt.
        // Return -1 to not add this case to the corpus.
        return -1;
    }
    let module_object = compiled.to_handle_checked();
    let mut instance = DirectHandle::<WasmInstanceObject>::new();
    if !WasmEngine::sync_instantiate(
        get_wasm_engine(),
        i_isolate,
        &raw mut thrower,
        module_object,
        MaybeDirectHandle::<JSReceiver>::new(),
        MaybeDirectHandle::<Map>::new(),
    )
    .to_handle(&raw mut instance)
    {
        // The only reason to fail the second instantiation should be OOM. This can
        // happen e.g. for memories with a very big initial size especially on 32
        // bit platforms.
        if !strstr_str(ErrorThrower::error_msg(&raw mut thrower), c"Out of memory".as_ptr()).is_null() {
            // Return -1 to not add this case to the corpus.
            return -1;
        }
        fatal!(c"Second instantiation failed unexpectedly: %s".as_ptr(), ErrorThrower::error_msg(&raw mut thrower));
    }
    let main_function = get_exported_function(i_isolate, instance, c"main".as_ptr()).to_handle_checked();
    let mut function_to_optimize = WasmExportedFunctionData::function_index(
        SharedFunctionInfo::wasm_exported_function_data(
            JSFunction::shared(main_function.arrow().arrow().arrow() as *const JSFunction).arrow(),
        )
        .arrow(),
    );
    if !optimize_main_function {
        function_to_optimize = function_to_optimize.wrapping_sub(1);
    }
    let deopt_count_begin = WasmEngine::get_deopts_executed_count(get_wasm_engine());
    let mut deopt_count_previous_iteration = deopt_count_begin;
    let num_callees = vector::<VariantI8I32, allocator<VariantI8I32>>::size(reference_results);
    let mut i: u32 = 0;
    while (i as usize) < num_callees {
        {
            let mut arguments: [DirectHandle<Object>; 1] = [DirectHandle::<Object>::from_direct_handle_smi(
                direct_handle_tagged::<TaggedSmi, Smi>(Smi::from_int(i as i32), i_isolate),
            )];
            rt::scoped!(UniquePtrArray_2<[i8; 0], *const i8>, exception = UniquePtrArray_2::<[i8; 0], *const i8>::new());
            let mut result_value = call_wasm_function_for_testing(
                i_isolate,
                instance,
                c"main".as_ptr(),
                vector_of_array_ref::<DirectHandle<Object>, 1>(&raw mut arguments).to_object_direct_handle_vector(),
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
            rt::scoped!(VariantI8I32, actual_result = VariantI8I32::new());
            if exception.to_bool() {
                VariantI8I32::assign_arg::<*const i8, 1>(&raw mut actual_result, exception.get());
            } else {
                VariantI8I32::assign_arg::<*mut i32, 0>(&raw mut actual_result, &raw mut result_value);
            }
            if ne(
                &raw const actual_result,
                vector::<VariantI8I32, allocator<VariantI8I32>>::index_mut(reference_results, i as usize),
            ) {
                ostream::shl(
                    print_i32(
                        print_str(
                            print_i32(
                                print_str(
                                    print_string(
                                        print_str(
                                            cerr.p(),
                                            c"Different results vs. reference run for callee ".as_ptr(),
                                        ),
                                        vector::<string, allocator<string>>::index_mut(&raw mut callees, i as usize),
                                    ),
                                    c": \nReference: ".as_ptr(),
                                ),
                                vector::<VariantI8I32, allocator<VariantI8I32>>::index_mut(
                                    reference_results,
                                    i as usize,
                                ),
                            ),
                            c"\nActual: ".as_ptr(),
                        ),
                        &raw const actual_result,
                    ),
                    Some(endl),
                );
                let _cmp = cmp_eq_impl(
                    &raw const actual_result,
                    vector::<VariantI8I32, allocator<VariantI8I32>>::index_mut(reference_results, i as usize),
                );
                rt::check!(_cmp, v8_fatal, c"actual_result == reference_results[i]");
                unreachable!();
            }
            let deopt_count = WasmEngine::get_deopts_executed_count(get_wasm_engine());
            if i != 0 && deopt_count == deopt_count_previous_iteration {
                // No deopt triggered. Skip the rest of the run as it won't provide
                // meaningful coverage for the deoptimizer.
                // Return -1 to prevent adding this case to the corpus if not a single
                // deopt was executed.
                return if deopt_count == deopt_count_begin { -1 } else { 0 };
            }
            deopt_count_previous_iteration = deopt_count;
            tier_up_now_for_testing(
                i_isolate,
                WasmInstanceObject::trusted_data(
                    instance.arrow().arrow().arrow(),
                    IsolateForSandbox::new::<Isolate>(i_isolate),
                ),
                function_to_optimize,
            );
        }
        i = i.wrapping_add(1);
    }
    0
}

#[cfg(feature = "v8_simple_wasm_deopt_fuzzer")]
pub unsafe fn llvm_fuzzer_initialize(argc: *mut i32, argv: *mut *mut *mut i8) -> i32 {
    // shared_heap and shared_strings are needed for
    // shared-everything-threads fuzzing.
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).shared_heap, true);
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).shared_strings, true);
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).wasm_shared, true);
    FuzzerSupport::initialize_fuzzer_support(argc, argv);
    0
}

#[cfg(feature = "v8_simple_wasm_deopt_fuzzer")]
pub unsafe fn llvm_fuzzer_test_one_input(data: *const u8, size: usize) -> i32 {
    fuzz_it(ConstVector::<u8>::with_data(data, size))
}
