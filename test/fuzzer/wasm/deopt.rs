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
use crate::lib::memory::{DefaultDeleteArray, UniquePtrArray, allocator};
use crate::lib::ostream::{ostream, print_str, print_string};
use crate::lib::sstream::stringstream;
use crate::lib::string::{string, strstr_str};
use crate::lib::string_view::string_view;
use crate::lib::type_traits::CallWithValAndVal;
use crate::lib::variant::{UnionAvailable_3, VariantI8I32};
use crate::lib::vector::vector;
use crate::src::base::logging::{check, check_2, fatal, unreachable, v8_fatal};
use crate::src::base::unique_array::{UniqueArray, unique_copy_of};
use crate::src::base::vector::{Vector, vector_of_2};
use crate::src::copies::lib::ostream::endl_plain;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle, direct_handle_tagged};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::wasm::fuzzing::random_module_generation::generate_wasm_module_for_deopt;
use crate::src::wasm::module_compiler::tier_up_now_for_testing;
use crate::src::wasm::wasm_engine::{WasmEngine, get_wasm_engine};
use crate::src::wasm::wasm_features::{CompileTimeImports, WasmEnabledFeatures};
use crate::src::wasm::wasm_module::ModuleWireBytes;
use crate::src::wasm::wasm_objects::{WasmInstanceObject, WasmModuleObject};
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
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn print_i32(out: Ptr<ostream>, result: Ptr<VariantI8I32>) -> Ptr<ostream> {
    visit(Ptr::to(&mut PrintI32Closure { out }), result);
    out
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrintI32Closure {
    pub out: Ptr<ostream>,
}

impl PrintI32Closure {
    #[inline]
    pub unsafe fn call_i32(&self, val: i32) { self.out.shl_i32(val); }

    #[inline]
    pub unsafe fn call_string(&self, val: Ptr<string>) { print_string(self.out, val); }
}

rt::forward!(PrintI32Closure as CallWithValAndVal<i32, Ptr<i32>>: call(&self, val: i32) = Self::call_i32);
rt::forward!(PrintI32Closure as CallWithValAndVal<Ptr<string>, Ptr<string>>: call(&self, val: Ptr<string>) = Self::call_string);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NearHeapLimitCallbackScope {
    pub isolate: Ptr<Isolate>,
    pub heap_limit_reached: bool,
    pub initial_limit: usize,
}

impl NearHeapLimitCallbackScope {
    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>) {
        self.m().isolate = isolate;
        self.m().heap_limit_reached = false;
        self.m().initial_limit = 0;
        self.isolate.heap_mut().add_near_heap_limit_callback(Some(Self::callback_plain), self.p().cast());
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.isolate.heap_mut().remove_near_heap_limit_callback(Some(Self::callback_plain), self.initial_limit);
    }

    #[inline]
    pub unsafe fn heap_limit_reached(&self) -> bool { self.heap_limit_reached }

    #[inline]
    pub unsafe fn callback(raw_data: Ptr<rt::c_void>, current_limit: usize, initial_limit: usize) -> usize {
        let data = raw_data.cast::<Self>();
        data.m().heap_limit_reached = true;
        data.isolate.terminate_execution();
        data.m().initial_limit = initial_limit;
        // Return a slightly raised limit, just to make it to the next
        // interrupt check point, where execution will terminate.
        rt::f64_to_usize(initial_limit as f64 * 1.25)
    }

    pub unsafe fn callback_plain(p0: *mut rt::c_void, p1: usize, p2: usize) -> usize {
        Self::callback(Ptr::new(p0), p1, p2)
    }
}

impl rt::Destroy for NearHeapLimitCallbackScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut NearHeapLimitCallbackScope) { NearHeapLimitCallbackScope::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnterDebuggingScope {
    pub isolate: Ptr<Isolate>,
}

impl EnterDebuggingScope {
    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>) -> Self {
        let this = Self { isolate };
        get_wasm_engine().enter_debugging_for_isolate(this.isolate);
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { get_wasm_engine().leave_debugging_for_isolate(self.isolate); }
}

impl rt::Destroy for EnterDebuggingScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut EnterDebuggingScope) { EnterDebuggingScope::destroy(&*this) }
}

pub unsafe fn perform_reference_run(
    ret: Ptr<vector<VariantI8I32, allocator<VariantI8I32>>>,
    callees: Ptr<vector<string, allocator<string>>>,
    wire_bytes: ModuleWireBytes,
    enabled_features: WasmEnabledFeatures,
    valid: bool,
    isolate: Ptr<Isolate>,
) {
    rt::scoped!(vector<VariantI8I32, allocator<VariantI8I32>>, results = vector::<VariantI8I32, allocator<VariantI8I32>>::new());
    rt::object!(eager_compile = FlagScope::<bool>::construct(V8_FLAGS.p().wasm_lazy_compilation.p(), false));
    // Reference runs use extra compile settings (like non-determinism detection),
    // which would be removed and replaced with a new liftoff function without
    // these options.
    rt::object!(no_liftoff_code_flushing = FlagScope::<bool>::construct(V8_FLAGS.p().flush_liftoff_code.p(), false));
    rt::scoped!(ErrorThrower, thrower = ErrorThrower::new(isolate, c"WasmFuzzerSyncCompileReference".p()));
    let mut max_steps = DEFAULT_MAX_FUZZER_EXECUTED_INSTRUCTIONS;
    // We aren't really debugging but this will prevent tier-up and other
    // "dynamic" behavior that we do not want to trigger during reference
    // execution. This also aligns well with the reference compilation compiling
    // with the ForDebugging liftoff option.
    let _debugging_scope = rt::scoped(EnterDebuggingScope::new(isolate));
    let mut module_object = <DirectHandle<WasmModuleObject>>::new();
    if !compile_reference_module(isolate, wire_bytes.module_bytes(), max_steps.p()).to_handle(module_object.p()) {
        *ret.m() = vector::new();
        return;
    }
    thrower.reset();
    check!(!isolate.has_exception(), c"!isolate->has_exception()");
    let mut instance = <DirectHandle<WasmInstanceObject>>::new();
    if !get_wasm_engine()
        .sync_instantiate(isolate, thrower.p(), module_object, MaybeDirectHandle::new(), MaybeDirectHandle::new())
        .to_handle(instance.p())
    {
        check!(thrower.error(), c"thrower.error()");
        // The only reason to fail the second instantiation should be OOM. This can
        // happen e.g. for memories with a very big initial size especially on 32
        // bit platforms.
        check_2!(
            strstr_str(thrower.error_msg(), c"Out of memory".p()),
            c"strstr(thrower.error_msg(), \"Out of memory\")"
        );
        *ret.m() = vector::new();
        return;
    }
    rt::object!(near_heap_limit = NearHeapLimitCallbackScope::construct(isolate));
    let mut i: u32 = 0;
    while (i as usize) < callees.size() {
        {
            // Before execution, there should be no dangling nondeterminism registered
            // on the engine.
            // DCHECK(!WasmEngine::had_nondeterminism());
            let mut arguments: [DirectHandle<Object, Handle<Object>>; 1] =
                [DirectHandle::<Object, Handle<Object>>::from_direct_handle_smi(direct_handle_tagged(
                    Smi::from_int(i as i32),
                    isolate,
                ))];
            rt::scoped!(
                UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>,
                exception = UniquePtrArray::<DefaultDeleteArray<[i8; 0]>, i8>::new()
            );
            let mut result = call_wasm_function_for_testing(
                isolate,
                instance,
                c"main".p(),
                vector_of_2(arguments.p()).to_vector(),
                exception.p(),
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
            if near_heap_limit.heap_limit_reached() {
                isolate.cancel_terminate_execution();
                break;
            }
            if exception.to_bool() {
                isolate.cancel_terminate_execution();
                if strcmp(exception.get().raw(), c"RangeError: Maximum call stack size exceeded".as_ptr()) == 0 {
                    // There was a stack overflow, which may happen nondeterministically. We
                    // cannot guarantee the behavior of the test module, and in particular
                    // it may not terminate.
                    break;
                }
                results.emplace_back_with_arg_3::<Ptr<i8>, _>(Ptr::to(&mut exception.get()));
            } else {
                results.emplace_back_with_arg_3::<Ptr<i32>, _>(result.p());
            }
        }
        i = i.wrapping_add(1);
    }
    thrower.reset();
    isolate.clear_exception();
    *ret.m() = vector::new_move(results.p());
}

pub unsafe fn configure_flags(isolate: Ptr<v8_isolate::Isolate>) {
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
    pub unsafe fn new(isolate: Ptr<v8_isolate::Isolate>) -> Self {
        let this = Self { _empty: 0 };
        // Disable the NativeModule cache. Different fuzzer iterations should not
        // interact with each other. Rerunning a fuzzer input (e.g. with
        // libfuzzer's "-runs=x" argument) should repeatedly test deoptimizations.
        // When caching the optimized code, only the first run will execute any
        // deopts.
        V8_FLAGS.wasm_native_module_cache.set(false);
        // We switch it to synchronous mode to avoid the nondeterminism of
        // background jobs finishing at random times.
        V8_FLAGS.wasm_sync_tier_up.set(true);
        // Enable the experimental features we want to fuzz. (Note that
        // EnableExperimentalWasmFeatures only enables pre-staged and staged
        // features.)
        V8_FLAGS.wasm_deopt.set(true);
        V8_FLAGS.wasm_inlining_call_indirect.set(true);
        // Make inlining more aggressive.
        V8_FLAGS.wasm_inlining_ignore_call_counts.set(true);
        V8_FLAGS.wasm_inlining_budget.set(V8_FLAGS.wasm_inlining_budget.to_value().wrapping_mul(5));
        V8_FLAGS.wasm_inlining_max_size.set(V8_FLAGS.wasm_inlining_max_size.to_value().wrapping_mul(5));
        V8_FLAGS.wasm_inlining_factor.set(V8_FLAGS.wasm_inlining_factor.to_value().wrapping_mul(5));
        // Allow mixed old and new EH instructions in the same module for fuzzing,
        // to help us test the interaction between the two EH proposals without
        // requiring multiple modules.
        V8_FLAGS.wasm_allow_mixed_eh_for_testing.set(true);
        // Enable other staged or experimental features and enforce flag
        // implications.
        enable_experimental_wasm_features(isolate);
        this
    }
}

pub static CONFIGURE_FLAGS_CONFIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub unsafe fn fuzz_it(data: Vector<u8>) -> i32 {
    let support = FuzzerSupport::get();
    let isolate = support.get_isolate();
    // Strictly enforce the input size limit as in fuzzer-common.h.
    if data.size() > MAX_FUZZER_INPUT_SIZE as usize {
        return 0;
    }
    let i_isolate = isolate.cast::<Isolate>();
    let _isolate_scope = rt::scoped(IsolateScope::new(isolate));
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    rt::object!(context_scope = ContextScope::construct(support.get_context()));
    configure_flags(isolate);
    rt::object!(try_catch = TryCatch::construct(isolate));
    rt::object!(allocator = AccountingAllocator::construct());
    rt::object!(zone = Zone::construct(allocator, c"FuzzIt".p()));
    // Clear recursive groups: The fuzzer creates random types in every run. These
    // are saved as recursive groups as part of the type canonicalizer, but types
    // from previous runs just waste memory.
    reset_type_canonicalizer(isolate);
    rt::scoped!(vector<string, allocator<string>>, callees = vector::<string, allocator<string>>::new());
    rt::scoped!(vector<string, allocator<string>>, inlinees = vector::<string, allocator<string>>::new());
    let buffer = generate_wasm_module_for_deopt(zone, data, callees.p(), inlinees.p()).to_vector();
    let wire_bytes = ModuleWireBytes::with_start(buffer.begin(), buffer.end());
    let enabled_features = WasmEnabledFeatures::from_isolate(i_isolate);
    let valid: bool = {
        rt::temp!(t, CompileTimeImports);
        get_wasm_engine().sync_validate(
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
    let optimize_main_function = inlinees.empty() || data.empty() || (*data.back() & 1) == 0;
    let assert_types = !data.empty() && (*data.back() & 2) != 0;
    rt::object!(assert_types_scope = FlagScope::<bool>::construct(V8_FLAGS.p().wasm_assert_types.p(), assert_types));
    if V8_FLAGS.wasm_fuzzer_gen_test.to_value() {
        rt::object!(os = StdoutStream::construct());
        rt::object!(flags = stringstream::construct());
        print_str(print_str(print_str(flags.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c" --allow-natives-syntax --wasm-deopt --wasm-inlining-ignore-call-counts --wasm-sync-tier-up --wasm-inlining-budget=".p()).shl_usize(V8_FLAGS.wasm_inlining_budget.to_value()), c" --wasm-inlining-max-size=".p()).shl_usize(V8_FLAGS.wasm_inlining_max_size.to_value()), c" --wasm-inlining-factor=".p()).shl_usize(V8_FLAGS.wasm_inlining_factor.to_value());
        // The deopt fuzzer generates a different call sequence.
        let emit_call_main = false;
        {
            rt::object!(string, t = flags.str());
            generate_test_case_stdout_stream(
                os,
                i_isolate,
                wire_bytes,
                valid,
                emit_call_main,
                t.to_basic_string_view(),
            );
        }
        // Emit helper.
        print_str(os.cast(), c"let maybeThrows = (fct, ...args) => {\n  try {\n    print(fct(...args));\n  } catch (e) {\n    print(`caught ${e}`);\n  }\n};\n\n".p());
        // Emit calls for the different call target indices each followed by an
        // explicit tier-up.
        rt::scoped!(string, fct = string::with_value(c"instance.exports.".p(), rt::zeroed!(allocator<i8>)));
        fct.append(Ptr::to(
            &mut rt::scoped(if optimize_main_function {
                string::with_value(c"main".p(), rt::zeroed!(allocator<i8>))
            } else {
                string::new_copy(inlinees.back_mut())
            })
            .0,
        ));
        let mut i: usize = 0;
        while i < callees.size() {
            print_str(
                print_string(
                    print_str(
                        print_str(os.cast(), c"maybeThrows(instance.exports.main, ".p()).shl_usize(i),
                        c");\n%WasmTierUpFunction(".p(),
                    ),
                    fct.p(),
                ),
                c");\n".p(),
            );
            i += 1;
        }
        os.cast::<ostream>().flush();
    }
    rt::scoped!(ErrorThrower, thrower = ErrorThrower::new(i_isolate, c"WasmFuzzerSyncCompile".p()));
    let compiled: MaybeDirectHandle<WasmModuleObject> = {
        rt::temp!(t, CompileTimeImports);
        rt::temp!(t_2, UniqueArray<u8>);
        rt::temp!(t_3, UniqueArray<u8>);
        get_wasm_engine().sync_compile(
            i_isolate,
            enabled_features,
            {
                compile_time_imports_for_fuzzing(t.p());
                t.live()
            },
            thrower.p(),
            {
                unique_copy_of(t_2.p(), buffer);
                t_3.p().construct_2(t_2.live());
                t_3.live()
            },
            string_view::new(),
            MaybeDirectHandle::new(),
        )
    };
    if !valid {
        fatal!(c"Generated module should validate, but got: %s\n".p(), thrower.error_msg());
    }
    rt::object!(vector<VariantI8I32, allocator<VariantI8I32>>, reference_results = perform_reference_run(callees.p(), wire_bytes, enabled_features, valid, i_isolate));
    if reference_results.size() < 2 {
        // If the first run already included non-determinism or aborted before
        // executing at least 2 callees (e.g. due to reaching max steps or stack
        // overflow), there isn't any value in compiling it as we need at least 2
        // callees to trigger a deopt.
        // Return -1 to not add this case to the corpus.
        return -1;
    }
    let module_object = compiled.to_handle_checked();
    let mut instance = <DirectHandle<WasmInstanceObject>>::new();
    if !get_wasm_engine()
        .sync_instantiate(i_isolate, thrower.p(), module_object, MaybeDirectHandle::new(), MaybeDirectHandle::new())
        .to_handle(instance.p())
    {
        rt::dcheck!(thrower.error());
        // The only reason to fail the second instantiation should be OOM. This can
        // happen e.g. for memories with a very big initial size especially on 32
        // bit platforms.
        if !strstr_str(thrower.error_msg(), c"Out of memory".p()).is_null() {
            // Return -1 to not add this case to the corpus.
            return -1;
        }
        fatal!(c"Second instantiation failed unexpectedly: %s".p(), thrower.error_msg());
    }
    rt::dcheck!(!thrower.error());
    let main_function = get_exported_function(i_isolate, instance, c"main".p()).to_handle_checked();
    let mut function_to_optimize = main_function.shared().wasm_exported_function_data().function_index();
    if !optimize_main_function {
        function_to_optimize = function_to_optimize.wrapping_sub(1);
    }
    let deopt_count_begin = get_wasm_engine().get_deopts_executed_count();
    let mut deopt_count_previous_iteration = deopt_count_begin;
    let num_callees = reference_results.size();
    let mut i: u32 = 0;
    while (i as usize) < num_callees {
        {
            let mut arguments: [DirectHandle<Object, Handle<Object>>; 1] =
                [DirectHandle::<Object, Handle<Object>>::from_direct_handle_smi(direct_handle_tagged(
                    Smi::from_int(i as i32),
                    i_isolate,
                ))];
            rt::scoped!(
                UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>,
                exception = UniquePtrArray::<DefaultDeleteArray<[i8; 0]>, i8>::new()
            );
            // DCHECK(!WasmEngine::had_nondeterminism());  // No dangling nondeterminism.
            let mut result_value = call_wasm_function_for_testing(
                i_isolate,
                instance,
                c"main".p(),
                vector_of_2(arguments.p()).to_vector(),
                exception.p(),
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
                actual_result.assign_arg::<string, 1, _, Ptr<UnionAvailable_3<1, string, 2>>>(exception.get());
            } else {
                actual_result.assign_arg::<i32, 0, _, ()>(result_value.p());
            }
            if ne(actual_result.p(), reference_results.index_mut(i as usize)) {
                print_i32(
                    print_str(
                        print_i32(
                            print_str(
                                print_string(
                                    print_str(cerr.p(), c"Different results vs. reference run for callee ".p()),
                                    callees.index_mut(i as usize),
                                ),
                                c": \nReference: ".p(),
                            ),
                            reference_results.index_mut(i as usize),
                        ),
                        c"\nActual: ".p(),
                    ),
                    actual_result.p(),
                )
                .shl(Some(endl_plain));
                let _cmp = cmp_eq_impl(actual_result.p(), reference_results.index_mut(i as usize));
                rt::check!(_cmp, v8_fatal, c"actual_result == reference_results[i]");
                unreachable!();
            }
            let deopt_count = get_wasm_engine().get_deopts_executed_count();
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
                instance.trusted_data(IsolateForSandbox::from_isolate(i_isolate)),
                function_to_optimize,
            );
        }
        i = i.wrapping_add(1);
    }
    0
}

#[cfg(feature = "v8_simple_wasm_deopt_fuzzer")]
pub unsafe fn llvm_fuzzer_initialize(argc: Ptr<i32>, argv: Ptr<Ptr<Ptr<i8>>>) -> i32 {
    // shared_heap and shared_strings are needed for
    // shared-everything-threads fuzzing.
    V8_FLAGS.shared_heap.set(true);
    V8_FLAGS.shared_strings.set(true);
    V8_FLAGS.wasm_shared.set(true);
    FuzzerSupport::initialize_fuzzer_support(argc, argv);
    0
}

#[cfg(feature = "v8_simple_wasm_deopt_fuzzer")]
pub unsafe fn llvm_fuzzer_test_one_input(data: Ptr<u8>, size: usize) -> i32 { fuzz_it(Vector::with_data(data, size)) }
