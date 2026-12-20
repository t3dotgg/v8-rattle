// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/function-compiler.cc, src/wasm/function-compiler.h

use crate::include::v8_internal::KB;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::unique_ptr::{
    unique_ptr_AssemblerBuffer, unique_ptr_AssumptionsJournal, unique_ptr_DebugSideTable,
    unique_ptr_LiftoffFrameDescriptionForDeopt, unique_ptr_OptimizedCompilationJob,
};
use crate::lib::__utility::pair::__Cr_make_pair_T_T_525_9be21;
use crate::lib::__vector::vector::{vector_WasmFunction, vector_pair_u32_u8};
use crate::opaque::ValidationFlagTag;
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_T_424_88ed3};
use crate::src::base::platform::elapsed_timer::ElapsedTimer;
use crate::src::base::platform::time::TimeTicks;
use crate::src::base::strong_alias::{StrongAlias, base_op_eq_T_T_b5b25};
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::vector::base_Vector_d161b;
use crate::src::codegen::code_desc::CodeDesc;
use crate::src::codegen::compiler::{CompilationJob, OptimizedCompilationJob};
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::common::globals::allocation_type;
use crate::src::compiler::turboshaft::wasm_turboshaft_compiler::{
    ExecuteTurboshaftWasmCompilation, TurboshaftCompilationJob,
};
use crate::src::compiler::wasm_compiler::{NewJSToWasmCompilationJob, WasmCompilationData};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::{FlagValues, v8_flags};
use crate::src::handles::handles::DirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::logging::code_events::{Logger, log_event_listener_code_tag};
use crate::src::logging::counters::{Counters, DelayedCounterUpdates, Histogram, StatsCounter, TimedHistogram};
use crate::src::logging::runtime_call_stats::RuntimeCallStats;
use crate::src::objects::abstract_code::AbstractCode;
use crate::src::objects::casting::internal_Cast_T_SourceLocation_520_cef79;
use crate::src::objects::code::Code;
use crate::src::objects::name::Name;
use crate::src::objects::string::String_;
use crate::src::utils::utils::PrintF;
use crate::src::wasm::baseline::liftoff_bailout_reasons::{LiftoffBailoutReason, kNoReason};
use crate::src::wasm::baseline::liftoff_compiler::{ExecuteLiftoffCompilation, LiftoffOptions, location_kind_for_deopt};
use crate::src::wasm::compilation_environment::{
    CompilationEnv, CompilationState, WireBytesStorage, WireBytesStorage_vtable,
};
use crate::src::wasm::function_body_decoder::{FunctionBody, ValidateFunctionBody};
use crate::src::wasm::value_type::CanonicalSig;
use crate::src::wasm::wasm_code_manager::{NativeModule, WasmCodeRefScope};
use crate::src::wasm::wasm_constants::kAnonymousFuncIndex;
use crate::src::wasm::wasm_engine::{GetWasmEngine, WasmEngine};
use crate::src::wasm::wasm_export_wrapper_cache::WasmExportWrapperCache;
use crate::src::wasm::wasm_features::WasmDetectedFeatures;
use crate::src::wasm::wasm_module::{ModuleWireBytes, WasmFunction, declared_function_index};
use crate::src::wasm::wasm_opcodes::IsJSCompatibleSignature;
use crate::src::wasm::wasm_result::Result_;
use crate::src::wasm::wasm_tier::{
    ExecutionTier, ExecutionTierToString, ForDebugging, execution_tier, kForDebugging, kNotForDebugging,
};
use crate::src::wasm::well_known_imports::WellKnownImport;
use crate::src::zone::zone::Zone;

impl WasmCompilationUnit {
    pub unsafe fn ExecuteCompilation(
        ret: *mut WasmCompilationResult,
        this: *mut Self,
        env: *mut CompilationEnv,
        wire_bytes_storage: *const WireBytesStorage,
        counter_updates: *mut DelayedCounterUpdates,
        detected: *mut WasmDetectedFeatures,
    ) {
        let func =
            vector_WasmFunction::op_index_const(&raw const (*(*env).module).functions, (*this).func_index_ as usize);
        let code: base_Vector_d161b<u8> = ((**(wire_bytes_storage as *const *const WireBytesStorage_vtable)).GetCode)(
            wire_bytes_storage,
            rt::same_bytes((*func).code),
        );
        let func_body = FunctionBody::new((*func).sig, (*func).code.offset(), code.begin(), code.end());
        let mut compile_timer = ElapsedTimer::new();
        if TimeTicks::IsHighResolution() {
            ElapsedTimer::Start(&raw mut compile_timer);
        }
        if FlagValues::trace_wasm_compiler.to_bool() {
            PrintF(
                c"Compiling wasm function %d with %s\n".as_ptr(),
                rt::va!((*this).func_index_, ExecutionTierToString((*this).tier_)),
            );
        }
        // When we compile functions while streaming a module, we let the compile
        // task also take care of validation. See {DecodeWasmModule} for an overview.
        // In the rare case when we create both a Liftoff and a Turbofan compilation
        // task up front, we currently validate twice; this is not expected to occur
        // in production.
        if base_op_eq_T_T_b5b25::<ValidationFlagTag>((*this).validation_, kMustValidate) {
            rt::local!(validation_zone, Zone);
            Zone::ctor(validation_zone, WasmEngine::allocator(GetWasmEngine()), c"ExecuteCompilation".as_ptr());
            let _validation_zone = rt::guard(validation_zone);
            if {
                rt::temp!(t_1, Result_<*mut rt::c_void>);
                ValidateFunctionBody(
                    t_1.p(),
                    validation_zone,
                    (*env).enabled_features,
                    (*env).module,
                    detected,
                    &raw const func_body,
                );
                Result_::<*mut rt::c_void>::failed(t_1.live())
            } {
                WasmCompilationResult::ctor(ret);
                return;
            }
        }
        WasmCompilationResult::ctor(ret);
        let _result = rt::guard(ret);
        let declared_index = declared_function_index((*env).module, (*this).func_index_);
        let on_4 = (*this).tier_;
        match on_4 {
            execution_tier::kNone => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            execution_tier::kLiftoff | execution_tier::kTurbofan => 'switch: {
                if on_4 == execution_tier::kLiftoff {
                    // The --wasm-tier-mask-for-testing flag can force functions to be
                    // compiled with TurboFan, and the --wasm-debug-mask-for-testing can force
                    // them to be compiled for debugging, see documentation.
                    // Tiering is not supported when we are generating compilation hints.
                    let mut try_liftoff = true;
                    if (*v8_flags.p()).wasm_tier_mask_for_testing.to_i32() != 0
                        && !(*v8_flags.p()).wasm_generate_compilation_hints.to_bool()
                        && !(*v8_flags.p()).trace_wasm_generate_compilation_hints.to_bool()
                    {
                        let must_use_liftoff =
                            (*v8_flags.p()).liftoff_only.to_bool() || (*this).for_debugging_ != kNotForDebugging;
                        let tiering_requested = declared_index < 32
                            && ((*v8_flags.p()).wasm_tier_mask_for_testing.to_i32()
                                & 1i32.wrapping_shl(declared_index as u32))
                                != 0;
                        if !must_use_liftoff && tiering_requested {
                            try_liftoff = false;
                        }
                    }
                    if try_liftoff {
                        let mut options = LiftoffOptions {
                            func_index: (*this).func_index_,
                            for_debugging: (*this).for_debugging_,
                            counter_updates,
                            detected_features: detected,
                            breakpoints: base_Vector_d161b::<i32>::new(),
                            dead_breakpoints: base_Vector_d161b::<i32>::new(),
                            debug_sidetable: std::ptr::null_mut::<unique_ptr_DebugSideTable>(),
                            max_steps: std::ptr::null_mut::<i32>(),
                            deopt_info_bytecode_offset: u32::MAX,
                            deopt_location_kind: location_kind_for_deopt::kNone,
                        };
                        // We do not use the debug side table, we only (optionally) pass it to
                        // cover different code paths in Liftoff for testing.
                        let mut unused_debug_sidetable = unique_ptr_DebugSideTable::new_157();
                        let _unused_debug_sidetable = rt::guard(&raw mut unused_debug_sidetable);
                        if declared_index < 32
                            && ((*v8_flags.p()).wasm_debug_mask_for_testing.to_i32()
                                & 1i32.wrapping_shl(declared_index as u32))
                                != 0
                        {
                            options.debug_sidetable = &raw mut unused_debug_sidetable;
                            if (*this).for_debugging_ == 0 {
                                options.for_debugging = kForDebugging;
                            }
                        }
                        if (*v8_flags.p()).wasm_code_coverage.to_bool() && options.for_debugging == kNotForDebugging {
                            options.for_debugging = kForDebugging;
                        }
                        {
                            rt::temp!(t_2, WasmCompilationResult);
                            ExecuteLiftoffCompilation(t_2.p(), env, &raw const func_body, &raw const options);
                            WasmCompilationResult::op_assign(ret, t_2.live());
                        }
                        if WasmCompilationResult::succeeded(ret) {
                            break 'switch;
                        }
                    }
                    // If --liftoff-only, do not fall back to turbofan, even if compilation
                    // failed.
                    if (*v8_flags.p()).liftoff_only.to_bool() {
                        break 'switch;
                    }
                    // If Liftoff failed, fall back to TurboFan.
                    // TODO(wasm): We could actually stop or remove the tiering unit for this
                    // function to avoid compiling it twice with TurboFan.
                }
                let mut data = WasmCompilationData::new(&raw const func_body);
                let _data = rt::guard(&raw mut data);
                data.func_index = (*this).func_index_;
                data.wire_bytes_storage = wire_bytes_storage;
                data.validate_callees = (*this).validation_;
                {
                    rt::temp!(t_3, WasmCompilationResult);
                    ExecuteTurboshaftWasmCompilation(t_3.p(), env, &raw mut data, detected, counter_updates);
                    WasmCompilationResult::op_assign(ret, t_3.live());
                }
                // In exceptional cases it can happen that compilation requests for
                // debugging end up being executed by Turbofan, e.g. if Liftoff bails out
                // because of unsupported features or the --wasm-tier-mask-for-testing is
                // set. In that case we set the for_debugging field for the TurboFan
                // result to match the requested for_debugging_.
                (*ret).for_debugging = (*this).for_debugging_;
            }
            _ => {}
        }
        DelayedCounterUpdates::AddIncrement(
            counter_updates,
            rt::MemberFn::new(Counters::wasm_generated_code_size as unsafe fn(*mut Counters) -> *mut StatsCounter),
            (*ret).code_desc.instr_size,
        );
        DelayedCounterUpdates::AddIncrement(
            counter_updates,
            rt::MemberFn::new(Counters::wasm_reloc_size as unsafe fn(*mut Counters) -> *mut StatsCounter),
            (*ret).code_desc.reloc_size,
        );
        DelayedCounterUpdates::AddIncrement(
            counter_updates,
            rt::MemberFn::new(Counters::wasm_deopt_data_size as unsafe fn(*mut Counters) -> *mut StatsCounter),
            UniqueArray::<u8, *mut u8>::size(&raw const (*ret).deopt_data) as i32,
        );
        (*ret).func_index = (*this).func_index_;
        if compile_timer.IsStarted() {
            let compile_time = ElapsedTimer::Elapsed(&raw const compile_timer);
            if rt::ptr_diff(func_body.end, func_body.start) >= (100 * KB) as isize {
                let huge_size_histogram: rt::MemberFn = rt::MemberFn::new(
                    Counters::wasm_wasm_huge_function_size_bytes as unsafe fn(*mut Counters) -> *mut Histogram,
                );
                DelayedCounterUpdates::AddSample(
                    counter_updates,
                    huge_size_histogram,
                    rt::ptr_diff(func_body.end, func_body.start) as i32,
                );
                DelayedCounterUpdates::AddTimedSample(
                    counter_updates,
                    rt::MemberFn::new(
                        Counters::wasm_compile_huge_function_time as unsafe fn(*mut Counters) -> *mut TimedHistogram,
                    ),
                    compile_time,
                );
            }
            let compile_time_histogram: rt::MemberFn = rt::MemberFn::new(
                Counters::wasm_compile_wasm_function_time as unsafe fn(*mut Counters) -> *mut TimedHistogram,
            );
            DelayedCounterUpdates::AddTimedSample(counter_updates, compile_time_histogram, compile_time);
        }
        core::mem::forget(_result);
    }

    pub unsafe fn CompileWasmFunction(
        native_module: *mut NativeModule,
        detected: *mut WasmDetectedFeatures,
        function: *const WasmFunction,
        tier: ExecutionTier,
    ) {
        ModuleWireBytes::new(NativeModule::wire_bytes(native_module));
        let mut unit = Self::new((*function).func_index as i32, tier, kNotForDebugging, kAlreadyValidated);
        let mut env = CompilationEnv::ForModule(native_module);
        let _env = rt::guard(&raw mut env);
        rt::local!(result, WasmCompilationResult);
        Self::ExecuteCompilation(
            result,
            &raw mut unit,
            &raw mut env,
            rt::scoped(CompilationState::GetWireBytesStorage(NativeModule::compilation_state(native_module))).0.get(),
            NativeModule::counter_updates(native_module),
            detected,
        );
        let _result = rt::guard(result);
        if WasmCompilationResult::succeeded(result) {
            rt::local!(code_ref_scope, WasmCodeRefScope);
            WasmCodeRefScope::ctor(code_ref_scope);
            let _code_ref_scope = rt::guard(code_ref_scope);
            NativeModule::PublishCode(native_module, NativeModule::AddCompiledCode(native_module, result));
        } else {
            CompilationState::SetError(NativeModule::compilation_state(native_module));
        }
    }
}

impl JSToWasmWrapperCompilationUnit {
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, sig: *const CanonicalSig) {
        (*this).isolate_ = isolate;
        (*this).sig_ = sig;
        (*this).job_ = if FlagValues::wasm_jitless.to_bool() {
            unique_ptr_OptimizedCompilationJob::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
        } else {
            NewJSToWasmCompilationJob(isolate, sig)
        };
        if !FlagValues::wasm_jitless.to_bool() {
            let info =
                TurboshaftCompilationJob::compilation_info((*this).job_.get() as *const TurboshaftCompilationJob);
            if OptimizedCompilationInfo::trace_turbo_graph(info) {
                // Make sure that code tracer is initialized on the main thread if tracing
                // is enabled.
                Isolate::GetCodeTracer(isolate);
            }
        }
    }

    pub unsafe fn dtor(this: *mut Self) { unique_ptr_OptimizedCompilationJob::__Cr_dtor_0c186(&raw mut (*this).job_); }

    pub unsafe fn Execute(this: *mut Self) {
        if !FlagValues::wasm_jitless.to_bool() {
            let status = OptimizedCompilationJob::ExecuteJob(
                (*this).job_.op_arrow(),
                std::ptr::null_mut::<RuntimeCallStats>(),
                std::ptr::null_mut::<LocalIsolate>(),
            );
            let _cmp = base_CmpEQImpl_T_T_424_88ed3(status, CompilationJob::SUCCEEDED);
            rt::check!(_cmp, V8_Fatal, c"status == CompilationJob::SUCCEEDED");
        }
    }

    pub unsafe fn Finalize(this: *mut Self) -> DirectHandle<Code> {
        let status = OptimizedCompilationJob::FinalizeJob((*this).job_.op_arrow(), (*this).isolate_);
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(status, CompilationJob::SUCCEEDED);
        rt::check!(_cmp, V8_Fatal, c"status == CompilationJob::SUCCEEDED");
        let info = TurboshaftCompilationJob::compilation_info((*this).job_.get() as *const TurboshaftCompilationJob);
        let code = DirectHandle::<Code>::internal_new_T_674_f08ef(OptimizedCompilationInfo::code(info));
        if Isolate::IsLoggingCodeCreation((*this).isolate_) {
            let name = DirectHandle::<String_>::internal_new_T_674_f08ef(
                FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                    Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>,
                    rt::scoped(OptimizedCompilationInfo::GetDebugName(info)).0.get(),
                    allocation_type::kYoung,
                ),
            );
            Logger::CodeCreateEvent_DirectHandle_Name(
                Isolate::logger((*this).isolate_),
                log_event_listener_code_tag::kStub,
                internal_Cast_T_SourceLocation_520_cef79::<Code, AbstractCode>(code, SourceLocation::CurrentIfDebug()),
                DirectHandle::<Name>::new_T_669::<String_>(name),
            );
        }
        // Install the compiled wrapper in the cache now.
        WasmExportWrapperCache::Put((*this).isolate_, CanonicalSig::index((*this).sig_), code);
        let counters = Isolate::counters((*this).isolate_);
        StatsCounter::Increment(
            Counters::wasm_generated_code_size(counters),
            Code::body_size(code.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        );
        StatsCounter::Increment(
            Counters::wasm_reloc_size(counters),
            Code::relocation_size(code.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        );
        StatsCounter::Increment(Counters::wasm_compiled_export_wrapper(counters), 1);
        code
    }

    /// Run a compilation unit synchronously.
    pub unsafe fn CompileJSToWasmWrapper(isolate: *mut Isolate, sig: *const CanonicalSig) -> DirectHandle<Code> {
        // Run the compilation unit synchronously.
        rt::local!(unit, Self);
        Self::ctor(unit, isolate, sig);
        let _unit = rt::guard(unit);
        Self::Execute(unit);
        Self::Finalize(unit)
    }
}

pub const kAlreadyValidated: StrongAlias<ValidationFlagTag, bool> =
    StrongAlias::<ValidationFlagTag, bool> { value_: false, _of: std::marker::PhantomData };

pub const kMustValidate: StrongAlias<ValidationFlagTag, bool> =
    StrongAlias::<ValidationFlagTag, bool> { value_: true, _of: std::marker::PhantomData };

/// Stores assumptions that a Wasm compilation job made while executing,
/// so they can be checked for continued validity when the job finishes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssumptionsJournal {
    /// This is not particularly efficient, but it's probably good enough.
    /// For most compilations, this won't hold any entries. If it does
    /// hold entries, their number is expected to be small, because most
    /// functions don't call many imports, and many imports won't be
    /// specially recognized.
    pub imports_: vector_pair_u32_u8,
}

impl AssumptionsJournal {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_pair_u32_u8::__Cr_dtor_6810b(&raw mut (*this).imports_); }

    #[inline]
    pub unsafe fn new() -> Self { Self { imports_: vector_pair_u32_u8::new() } }

    #[inline]
    pub unsafe fn RecordAssumption(this: *mut Self, func_index: u32, status: WellKnownImport) {
        vector_pair_u32_u8::__Cr_push_back_T_780bf(
            &raw mut (*this).imports_,
            __Cr_make_pair_T_T_525_9be21::<u32, WellKnownImport>(func_index, status),
        );
    }

    #[inline]
    pub unsafe fn import_statuses(this: *mut Self) -> *const vector_pair_u32_u8 { &raw const (*this).imports_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCompilationResult {
    pub code_desc: CodeDesc,
    pub instr_buffer: unique_ptr_AssemblerBuffer,
    pub frame_slot_count: u32,
    pub ool_spill_count: u32,
    pub tagged_parameter_slots: u32,
    pub source_positions: UniqueArray<u8, *mut u8>,
    pub inlining_positions: UniqueArray<u8, *mut u8>,
    pub trapping_instructions_data: UniqueArray<u8, *mut u8>,
    pub deopt_data: UniqueArray<u8, *mut u8>,
    pub effect_handlers: UniqueArray<u8, *mut u8>,
    pub assumptions: unique_ptr_AssumptionsJournal,
    pub liftoff_frame_descriptions: unique_ptr_LiftoffFrameDescriptionForDeopt,
    pub func_index: i32,
    pub result_tier: ExecutionTier,
    pub kind: WasmCompilationResult_Kind,
    pub for_debugging: ForDebugging,
    pub frame_has_feedback_slot: bool,
    pub bailout_reason: LiftoffBailoutReason,
}

impl rt::Destroy for WasmCompilationResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmCompilationResult) { WasmCompilationResult::dtor(this) }
}

impl WasmCompilationResult {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unique_ptr_LiftoffFrameDescriptionForDeopt::__Cr_dtor_40dcb(&raw mut (*this).liftoff_frame_descriptions);
        unique_ptr_AssumptionsJournal::__Cr_dtor_ca6b9(&raw mut (*this).assumptions);
        UniqueArray::<u8, *mut u8>::base_dtor_4cf7b(&raw mut (*this).effect_handlers);
        UniqueArray::<u8, *mut u8>::base_dtor_4cf7b(&raw mut (*this).deopt_data);
        UniqueArray::<u8, *mut u8>::base_dtor_4cf7b(&raw mut (*this).trapping_instructions_data);
        UniqueArray::<u8, *mut u8>::base_dtor_4cf7b(&raw mut (*this).inlining_positions);
        UniqueArray::<u8, *mut u8>::base_dtor_4cf7b(&raw mut (*this).source_positions);
        unique_ptr_AssemblerBuffer::__Cr_dtor_7168a(&raw mut (*this).instr_buffer);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).code_desc = CodeDesc::new();
        (*this).instr_buffer = unique_ptr_AssemblerBuffer::new_157();
        (*this).frame_slot_count = 0;
        (*this).ool_spill_count = 0;
        (*this).tagged_parameter_slots = 0;
        (*this).source_positions = UniqueArray::<u8, *mut u8>::base_new_491a7();
        (*this).inlining_positions = UniqueArray::<u8, *mut u8>::base_new_491a7();
        (*this).trapping_instructions_data = UniqueArray::<u8, *mut u8>::base_new_491a7();
        (*this).deopt_data = UniqueArray::<u8, *mut u8>::base_new_491a7();
        (*this).effect_handlers = UniqueArray::<u8, *mut u8>::base_new_491a7();
        (*this).assumptions = unique_ptr_AssumptionsJournal::new_157();
        (*this).liftoff_frame_descriptions = unique_ptr_LiftoffFrameDescriptionForDeopt::new_157();
        (*this).func_index = kAnonymousFuncIndex;
        (*this).result_tier = execution_tier::kNone;
        (*this).kind = Self::kFunction;
        (*this).for_debugging = kNotForDebugging;
        (*this).frame_has_feedback_slot = false;
        (*this).bailout_reason = kNoReason;
    }

    #[inline]
    pub unsafe fn ctor_WasmCompilationResult_ref(this: *mut Self, p1: *mut Self) {
        (*this).code_desc = (*p1).code_desc;
        (*this).instr_buffer = unique_ptr_AssemblerBuffer::new(&raw mut (*p1).instr_buffer);
        (*this).frame_slot_count = (*p1).frame_slot_count;
        (*this).ool_spill_count = (*p1).ool_spill_count;
        (*this).tagged_parameter_slots = (*p1).tagged_parameter_slots;
        UniqueArray::<u8, *mut u8>::base_ctor_T_79_06f03(
            &raw mut (*this).source_positions,
            &raw mut (*p1).source_positions,
        );
        UniqueArray::<u8, *mut u8>::base_ctor_T_79_06f03(
            &raw mut (*this).inlining_positions,
            &raw mut (*p1).inlining_positions,
        );
        UniqueArray::<u8, *mut u8>::base_ctor_T_79_06f03(
            &raw mut (*this).trapping_instructions_data,
            &raw mut (*p1).trapping_instructions_data,
        );
        UniqueArray::<u8, *mut u8>::base_ctor_T_79_06f03(&raw mut (*this).deopt_data, &raw mut (*p1).deopt_data);
        UniqueArray::<u8, *mut u8>::base_ctor_T_79_06f03(
            &raw mut (*this).effect_handlers,
            &raw mut (*p1).effect_handlers,
        );
        (*this).assumptions = unique_ptr_AssumptionsJournal::new(&raw mut (*p1).assumptions);
        (*this).liftoff_frame_descriptions =
            unique_ptr_LiftoffFrameDescriptionForDeopt::new(&raw mut (*p1).liftoff_frame_descriptions);
        (*this).func_index = (*p1).func_index;
        (*this).result_tier = (*p1).result_tier;
        (*this).kind = (*p1).kind;
        (*this).for_debugging = (*p1).for_debugging;
        (*this).frame_has_feedback_slot = (*p1).frame_has_feedback_slot;
        (*this).bailout_reason = (*p1).bailout_reason;
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        (*this).code_desc = (*p1).code_desc;
        unique_ptr_AssemblerBuffer::op_assign_unique_ptr_AssemblerBuffer_ref(
            &raw mut (*this).instr_buffer,
            &raw mut (*p1).instr_buffer,
        );
        (*this).frame_slot_count = (*p1).frame_slot_count;
        (*this).ool_spill_count = (*p1).ool_spill_count;
        (*this).tagged_parameter_slots = (*p1).tagged_parameter_slots;
        UniqueArray::<u8, *mut u8>::base_op_assign_T_85_a9415(
            &raw mut (*this).source_positions,
            &raw mut (*p1).source_positions,
        );
        UniqueArray::<u8, *mut u8>::base_op_assign_T_85_a9415(
            &raw mut (*this).inlining_positions,
            &raw mut (*p1).inlining_positions,
        );
        UniqueArray::<u8, *mut u8>::base_op_assign_T_85_a9415(
            &raw mut (*this).trapping_instructions_data,
            &raw mut (*p1).trapping_instructions_data,
        );
        UniqueArray::<u8, *mut u8>::base_op_assign_T_85_a9415(&raw mut (*this).deopt_data, &raw mut (*p1).deopt_data);
        UniqueArray::<u8, *mut u8>::base_op_assign_T_85_a9415(
            &raw mut (*this).effect_handlers,
            &raw mut (*p1).effect_handlers,
        );
        unique_ptr_AssumptionsJournal::op_assign_unique_ptr_AssumptionsJournal_ref(
            &raw mut (*this).assumptions,
            &raw mut (*p1).assumptions,
        );
        unique_ptr_LiftoffFrameDescriptionForDeopt::op_assign_unique_ptr_LiftoffFrameDescriptionForDeopt_ref(
            &raw mut (*this).liftoff_frame_descriptions,
            &raw mut (*p1).liftoff_frame_descriptions,
        );
        (*this).func_index = (*p1).func_index;
        (*this).result_tier = (*p1).result_tier;
        (*this).kind = (*p1).kind;
        (*this).for_debugging = (*p1).for_debugging;
        (*this).frame_has_feedback_slot = (*p1).frame_has_feedback_slot;
        (*this).bailout_reason = (*p1).bailout_reason;
        this
    }
}

pub type WasmCompilationResult_Kind = i8;
impl WasmCompilationResult {
    pub const kFunction: WasmCompilationResult_Kind = 0;
    pub const kWasmToJsWrapper: WasmCompilationResult_Kind = 1;
    pub const kStackEntryWrapper: WasmCompilationResult_Kind = 2;

    #[inline]
    pub unsafe fn succeeded(this: *const Self) -> bool { !(*this).code_desc.buffer.is_null() }

    #[inline]
    pub unsafe fn failed(this: *const Self) -> bool { !Self::succeeded(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCompilationUnit {
    pub func_index_: i32,
    pub tier_: ExecutionTier,
    pub for_debugging_: ForDebugging,
    pub validation_: StrongAlias<ValidationFlagTag, bool>,
}

impl WasmCompilationUnit {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *const Self) -> *mut Self {
        (*this).func_index_ = (*p1).func_index_;
        (*this).tier_ = (*p1).tier_;
        (*this).for_debugging_ = (*p1).for_debugging_;
        (*this).validation_ = (*p1).validation_;
        this
    }

    #[inline]
    pub unsafe fn new(
        index: i32,
        tier: ExecutionTier,
        for_debugging: ForDebugging,
        validation: StrongAlias<ValidationFlagTag, bool>,
    ) -> Self {
        Self { func_index_: index, tier_: tier, for_debugging_: for_debugging, validation_: validation }
    }

    #[inline]
    pub unsafe fn tier(self) -> ExecutionTier { self.tier_ }

    #[inline]
    pub unsafe fn for_debugging(self) -> ForDebugging { self.for_debugging_ }

    #[inline]
    pub unsafe fn func_index(self) -> i32 { self.func_index_ }
}

/// TODO(jkummerow): Most of this could move into the .cc file.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSToWasmWrapperCompilationUnit {
    /// Wrapper compilation is bound to an isolate. Concurrent accesses to the
    /// isolate (during the "Execute" phase) must be audited carefully, i.e. we
    /// should only access immutable information (like the root table). The isolate
    /// is guaranteed to be alive when this unit executes.
    pub isolate_: *mut Isolate,
    pub sig_: *const CanonicalSig,
    pub job_: unique_ptr_OptimizedCompilationJob,
}

impl rt::Destroy for JSToWasmWrapperCompilationUnit {
    #[inline(always)]
    unsafe fn destroy(this: *mut JSToWasmWrapperCompilationUnit) { JSToWasmWrapperCompilationUnit::dtor(this) }
}

#[inline]
pub unsafe fn CanUseGenericJsToWasmWrapper(sig: *const CanonicalSig) -> bool {
    (*v8_flags.p()).wasm_generic_wrapper.to_bool() && IsJSCompatibleSignature(sig)
}
