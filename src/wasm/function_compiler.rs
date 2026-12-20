// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/function-compiler.cc, src/wasm/function-compiler.h

use crate::include::v8_internal::KB;
use crate::include::v8_maybe::Destroy;
use crate::lib::memory::{NewWithIsolateAndState, allocator, default_delete, unique_ptr};
use crate::lib::utility::make_pair;
use crate::lib::vector::{VectorU32PairWellKnownImport, vector};
use crate::opaque::ValidationFlagTag;
use crate::src::base::logging::{unreachable, v8_fatal};
use crate::src::base::platform::elapsed_timer::ElapsedTimer;
use crate::src::base::platform::time::TimeTicks;
use crate::src::base::strong_alias::{Validation, eq};
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::vector::ConstVector;
use crate::src::codegen::assembler::AssemblerBuffer;
use crate::src::codegen::code_desc::CodeDesc;
use crate::src::codegen::compiler::{CompilationJobStatus, OptimizedCompilationJob};
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::common::globals::{AllocationType, SYSTEM_POINTER_SIZE};
use crate::src::compiler::turboshaft::wasm_turboshaft_compiler::{
    TurboshaftCompilationJob, execute_turboshaft_wasm_compilation,
};
use crate::src::compiler::wasm_compiler::{WasmCompilationData, new_js_to_wasm_compilation_job};
use crate::src::copies::base::logging::cmp_eq_impl_compilation_job_status;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles::DirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::memory_pool::ConstructMove;
use crate::src::logging::code_events::{CodeTag, Logger};
use crate::src::logging::counters::{Counters, DelayedCounterUpdates, Histogram, StatsCounter, TimedHistogram};
use crate::src::logging::runtime_call_stats::RuntimeCallStats;
use crate::src::objects::abstract_code::AbstractCode;
use crate::src::objects::casting::cast;
use crate::src::objects::code::Code;
use crate::src::objects::name::Name;
use crate::src::objects::string::String;
use crate::src::utils::utils::print_f;
use crate::src::wasm::baseline::liftoff_bailout_reasons::LiftoffBailoutReason;
use crate::src::wasm::baseline::liftoff_compiler::{LiftoffOptions, LocationKindForDeopt, execute_liftoff_compilation};
use crate::src::wasm::compilation_environment::{CompilationEnv, CompilationState, WireBytesStorage};
use crate::src::wasm::function_body_decoder::{FunctionBody, validate_function_body};
use crate::src::wasm::value_type::CanonicalSig;
use crate::src::wasm::wasm_code_manager::{NativeModule, WasmCodeRefScope};
use crate::src::wasm::wasm_constants::ANONYMOUS_FUNC_INDEX;
use crate::src::wasm::wasm_debug::DebugSideTable;
use crate::src::wasm::wasm_deopt_data::LiftoffFrameDescriptionForDeopt;
use crate::src::wasm::wasm_engine::{WasmEngine, get_wasm_engine};
use crate::src::wasm::wasm_export_wrapper_cache::WasmExportWrapperCache;
use crate::src::wasm::wasm_features::WasmDetectedFeatures;
use crate::src::wasm::wasm_module::{ModuleWireBytes, WasmFunction, declared_function_index};
use crate::src::wasm::wasm_opcodes::is_js_compatible_signature;
use crate::src::wasm::wasm_result::VoidResult;
use crate::src::wasm::wasm_tier::{ExecutionTier, ForDebugging, execution_tier_to_string};
use crate::src::wasm::well_known_imports::WellKnownImport;
use crate::src::zone::zone::Zone;

pub const ALREADY_VALIDATED: Validation = Validation { value: false, _of: std::marker::PhantomData };

pub const MUST_VALIDATE: Validation = Validation { value: true, _of: std::marker::PhantomData };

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
    pub imports: VectorU32PairWellKnownImport,
}

impl AssumptionsJournal {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { VectorU32PairWellKnownImport::destroy(&raw mut (*this).imports); }
}

rt::forward!(AssumptionsJournal as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl AssumptionsJournal {
    #[inline]
    pub unsafe fn new() -> Self { Self { imports: VectorU32PairWellKnownImport::new() } }

    #[inline]
    pub unsafe fn record_assumption(this: *mut Self, func_index: u32, status: WellKnownImport) {
        VectorU32PairWellKnownImport::push_back_move(
            &raw mut (*this).imports,
            make_pair::<u32, WellKnownImport>(func_index, status),
        );
    }

    #[inline]
    pub unsafe fn import_statuses(this: *mut Self) -> *const VectorU32PairWellKnownImport { &raw const (*this).imports }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCompilationResult {
    pub code_desc: CodeDesc,
    pub instr_buffer: unique_ptr<AssemblerBuffer, default_delete<AssemblerBuffer>>,
    pub frame_slot_count: u32,
    pub ool_spill_count: u32,
    pub tagged_parameter_slots: u32,
    pub source_positions: UniqueArray<u8>,
    pub inlining_positions: UniqueArray<u8>,
    pub trapping_instructions_data: UniqueArray<u8>,
    pub deopt_data: UniqueArray<u8>,
    pub effect_handlers: UniqueArray<u8>,
    pub assumptions: unique_ptr<AssumptionsJournal, default_delete<AssumptionsJournal>>,
    pub liftoff_frame_descriptions:
        unique_ptr<LiftoffFrameDescriptionForDeopt, default_delete<LiftoffFrameDescriptionForDeopt>>,
    pub func_index: i32,
    pub result_tier: ExecutionTier,
    pub kind: WasmCompilationResultKind,
    pub for_debugging: ForDebugging,
    pub frame_has_feedback_slot: bool,
    pub bailout_reason: LiftoffBailoutReason,
}

impl WasmCompilationResult {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<LiftoffFrameDescriptionForDeopt, default_delete<LiftoffFrameDescriptionForDeopt>>::destroy_2::<()>(
            &raw mut (*this).liftoff_frame_descriptions,
        );
        unique_ptr::<AssumptionsJournal, default_delete<AssumptionsJournal>>::destroy_2::<()>(
            &raw mut (*this).assumptions,
        );
        <UniqueArray<u8>>::destroy(&raw mut (*this).effect_handlers);
        <UniqueArray<u8>>::destroy(&raw mut (*this).deopt_data);
        <UniqueArray<u8>>::destroy(&raw mut (*this).trapping_instructions_data);
        <UniqueArray<u8>>::destroy(&raw mut (*this).inlining_positions);
        <UniqueArray<u8>>::destroy(&raw mut (*this).source_positions);
        unique_ptr::<AssemblerBuffer, default_delete<AssemblerBuffer>>::destroy::<(), (), ()>(
            &raw mut (*this).instr_buffer,
        );
    }
}

rt::forward!(WasmCompilationResult as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

#[repr(i8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum WasmCompilationResultKind {
    Function,
    WasmToJsWrapper,
    StackEntryWrapper,
}

impl WasmCompilationResult {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).code_desc = CodeDesc::new();
        (*this).instr_buffer = unique_ptr::<AssemblerBuffer, default_delete<AssemblerBuffer>>::new();
        (*this).frame_slot_count = 0;
        (*this).ool_spill_count = 0;
        (*this).tagged_parameter_slots = 0;
        (*this).source_positions = <UniqueArray<u8>>::new();
        (*this).inlining_positions = <UniqueArray<u8>>::new();
        (*this).trapping_instructions_data = <UniqueArray<u8>>::new();
        (*this).deopt_data = <UniqueArray<u8>>::new();
        (*this).effect_handlers = <UniqueArray<u8>>::new();
        (*this).assumptions = unique_ptr::<AssumptionsJournal, default_delete<AssumptionsJournal>>::new();
        (*this).liftoff_frame_descriptions =
            unique_ptr::<LiftoffFrameDescriptionForDeopt, default_delete<LiftoffFrameDescriptionForDeopt>>::new();
        (*this).func_index = ANONYMOUS_FUNC_INDEX;
        (*this).result_tier = ExecutionTier::None;
        (*this).kind = WasmCompilationResultKind::Function;
        (*this).for_debugging = ForDebugging::NotForDebugging;
        (*this).frame_has_feedback_slot = false;
        (*this).bailout_reason = LiftoffBailoutReason::NoReason;
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        (*this).code_desc = (*other).code_desc;
        (*this).instr_buffer =
            unique_ptr::<AssemblerBuffer, default_delete<AssemblerBuffer>>::new_move(&raw mut (*other).instr_buffer);
        (*this).frame_slot_count = (*other).frame_slot_count;
        (*this).ool_spill_count = (*other).ool_spill_count;
        (*this).tagged_parameter_slots = (*other).tagged_parameter_slots;
        <UniqueArray<u8>>::construct(&raw mut (*this).source_positions, &raw mut (*other).source_positions);
        <UniqueArray<u8>>::construct(&raw mut (*this).inlining_positions, &raw mut (*other).inlining_positions);
        <UniqueArray<u8>>::construct(
            &raw mut (*this).trapping_instructions_data,
            &raw mut (*other).trapping_instructions_data,
        );
        <UniqueArray<u8>>::construct(&raw mut (*this).deopt_data, &raw mut (*other).deopt_data);
        <UniqueArray<u8>>::construct(&raw mut (*this).effect_handlers, &raw mut (*other).effect_handlers);
        (*this).assumptions = unique_ptr::<AssumptionsJournal, default_delete<AssumptionsJournal>>::new_move(
            &raw mut (*other).assumptions,
        );
        (*this).liftoff_frame_descriptions = unique_ptr::<
            LiftoffFrameDescriptionForDeopt,
            default_delete<LiftoffFrameDescriptionForDeopt>,
        >::new_move(&raw mut (*other).liftoff_frame_descriptions);
        (*this).func_index = (*other).func_index;
        (*this).result_tier = (*other).result_tier;
        (*this).kind = (*other).kind;
        (*this).for_debugging = (*other).for_debugging;
        (*this).frame_has_feedback_slot = (*other).frame_has_feedback_slot;
        (*this).bailout_reason = (*other).bailout_reason;
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        (*this).code_desc = (*other).code_desc;
        unique_ptr::<AssemblerBuffer, default_delete<AssemblerBuffer>>::assign_move::<(), (), ()>(
            &raw mut (*this).instr_buffer,
            &raw mut (*other).instr_buffer,
        );
        (*this).frame_slot_count = (*other).frame_slot_count;
        (*this).ool_spill_count = (*other).ool_spill_count;
        (*this).tagged_parameter_slots = (*other).tagged_parameter_slots;
        <UniqueArray<u8>>::assign(&raw mut (*this).source_positions, &raw mut (*other).source_positions);
        <UniqueArray<u8>>::assign(&raw mut (*this).inlining_positions, &raw mut (*other).inlining_positions);
        <UniqueArray<u8>>::assign(
            &raw mut (*this).trapping_instructions_data,
            &raw mut (*other).trapping_instructions_data,
        );
        <UniqueArray<u8>>::assign(&raw mut (*this).deopt_data, &raw mut (*other).deopt_data);
        <UniqueArray<u8>>::assign(&raw mut (*this).effect_handlers, &raw mut (*other).effect_handlers);
        unique_ptr::<AssumptionsJournal, default_delete<AssumptionsJournal>>::assign_move_unique_ptr(
            &raw mut (*this).assumptions,
            &raw mut (*other).assumptions,
        );
        unique_ptr::<LiftoffFrameDescriptionForDeopt, default_delete<LiftoffFrameDescriptionForDeopt>>::assign_move_unique_ptr(&raw mut (*this).liftoff_frame_descriptions, &raw mut (*other).liftoff_frame_descriptions);
        (*this).func_index = (*other).func_index;
        (*this).result_tier = (*other).result_tier;
        (*this).kind = (*other).kind;
        (*this).for_debugging = (*other).for_debugging;
        (*this).frame_has_feedback_slot = (*other).frame_has_feedback_slot;
        (*this).bailout_reason = (*other).bailout_reason;
        this
    }

    #[inline]
    pub unsafe fn succeeded(this: *const Self) -> bool { !(*this).code_desc.buffer.is_null() }

    #[inline]
    pub unsafe fn failed(this: *const Self) -> bool { !Self::succeeded(this) }
}

impl rt::Destroy for WasmCompilationResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmCompilationResult) { WasmCompilationResult::destroy(this) }
}

rt::forward!(WasmCompilationResult as ConstructMove<*mut WasmCompilationResult, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *mut Self) = Self::construct_move);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCompilationUnit {
    pub func_index: i32,
    pub tier: ExecutionTier,
    pub for_debugging: ForDebugging,
    pub validation: Validation,
}

impl WasmCompilationUnit {
    #[inline]
    pub unsafe fn assign(this: *mut Self, other: *const Self) -> *mut Self {
        (*this).func_index = (*other).func_index;
        (*this).tier = (*other).tier;
        (*this).for_debugging = (*other).for_debugging;
        (*this).validation = (*other).validation;
        this
    }

    #[inline]
    pub unsafe fn new(index: i32, tier: ExecutionTier, for_debugging: ForDebugging, validation: Validation) -> Self {
        Self { func_index: index, tier, for_debugging, validation }
    }

    #[inline]
    pub unsafe fn tier(self) -> ExecutionTier { self.tier }

    #[inline]
    pub unsafe fn for_debugging(self) -> ForDebugging { self.for_debugging }

    #[inline]
    pub unsafe fn func_index(self) -> i32 { self.func_index }
}

rt::forward!(WasmCompilationUnit as NewWithIsolateAndState<i32, ExecutionTier, ForDebugging, Validation>: new(index: i32, tier: ExecutionTier, for_debugging: ForDebugging, validation: Validation) -> Self = Self::new);

const _: () = assert!(size_of::<WasmCompilationUnit>() <= (2 * SYSTEM_POINTER_SIZE) as usize);

/// TODO(jkummerow): Most of this could move into the .cc file.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSToWasmWrapperCompilationUnit {
    /// Wrapper compilation is bound to an isolate. Concurrent accesses to the
    /// isolate (during the "Execute" phase) must be audited carefully, i.e. we
    /// should only access immutable information (like the root table). The isolate
    /// is guaranteed to be alive when this unit executes.
    pub isolate: *mut Isolate,
    pub sig: *const CanonicalSig,
    pub job: unique_ptr<OptimizedCompilationJob, default_delete<OptimizedCompilationJob>>,
}

impl rt::Destroy for JSToWasmWrapperCompilationUnit {
    #[inline(always)]
    unsafe fn destroy(this: *mut JSToWasmWrapperCompilationUnit) { JSToWasmWrapperCompilationUnit::destroy(this) }
}

#[inline]
pub unsafe fn can_use_generic_js_to_wasm_wrapper(sig: *const CanonicalSig) -> bool {
    V8_FLAGS.wasm_generic_wrapper.to_bool() && is_js_compatible_signature(sig)
}

impl WasmCompilationUnit {
    pub unsafe fn execute_compilation(
        ret: *mut WasmCompilationResult,
        this: *mut Self,
        env: *mut CompilationEnv,
        wire_bytes_storage: *const WireBytesStorage,
        counter_updates: *mut DelayedCounterUpdates,
        detected: *mut WasmDetectedFeatures,
    ) {
        let func = vector::<WasmFunction, allocator<WasmFunction>>::index(
            &raw const (*(*env).module).functions,
            (*this).func_index as usize,
        );
        let code = WireBytesStorage::get_code(wire_bytes_storage, (*func).code);
        let func_body = FunctionBody::new((*func).sig, (*func).code.offset(), code.begin(), code.end());
        let mut compile_timer = ElapsedTimer::new();
        if TimeTicks::is_high_resolution() {
            ElapsedTimer::start(&raw mut compile_timer);
        }
        if FlagValues::TRACE_WASM_COMPILER.to_bool() {
            print_f(
                c"Compiling wasm function %d with %s\n".as_ptr(),
                rt::va!((*this).func_index, execution_tier_to_string((*this).tier)),
            );
        }
        // When we compile functions while streaming a module, we let the compile
        // task also take care of validation. See {decode_wasm_module} for an overview.
        // In the rare case when we create both a Liftoff and a Turbofan compilation
        // task up front, we currently validate twice; this is not expected to occur
        // in production.
        if eq::<ValidationFlagTag>((*this).validation, MUST_VALIDATE) {
            rt::object!(
                validation_zone =
                    Zone::construct(WasmEngine::allocator(get_wasm_engine()), c"ExecuteCompilation".as_ptr())
            );
            if {
                rt::temp!(t, VoidResult);
                validate_function_body(
                    t.p(),
                    validation_zone,
                    (*env).enabled_features,
                    (*env).module,
                    detected,
                    &raw const func_body,
                );
                VoidResult::failed(t.live())
            } {
                WasmCompilationResult::construct(ret);
                return;
            }
        }
        WasmCompilationResult::construct(ret);
        let _result = rt::guard(ret);
        let declared_index = declared_function_index((*env).module, (*this).func_index);
        let on = (*this).tier;
        match on {
            ExecutionTier::None => {
                unreachable!();
            }
            ExecutionTier::Liftoff | ExecutionTier::Turbofan => 'switch: {
                if on == ExecutionTier::Liftoff {
                    // The --wasm-tier-mask-for-testing flag can force functions to be
                    // compiled with TurboFan, and the --wasm-debug-mask-for-testing can force
                    // them to be compiled for debugging, see documentation.
                    // Tiering is not supported when we are generating compilation hints.
                    let mut try_liftoff = true;
                    if V8_FLAGS.wasm_tier_mask_for_testing.to_i32() != 0
                        && !V8_FLAGS.wasm_generate_compilation_hints.to_bool()
                        && !V8_FLAGS.trace_wasm_generate_compilation_hints.to_bool()
                    {
                        let must_use_liftoff = V8_FLAGS.liftoff_only.to_bool()
                            || !matches!((*this).for_debugging, ForDebugging::NotForDebugging);
                        let tiering_requested = declared_index < 32
                            && (V8_FLAGS.wasm_tier_mask_for_testing.to_i32()
                                & 1i32.wrapping_shl(declared_index as u32))
                                != 0;
                        if !must_use_liftoff && tiering_requested {
                            try_liftoff = false;
                        }
                    }
                    if try_liftoff {
                        let mut options = LiftoffOptions {
                            func_index: (*this).func_index,
                            for_debugging: (*this).for_debugging,
                            counter_updates,
                            detected_features: detected,
                            breakpoints: ConstVector::<i32>::new(),
                            dead_breakpoints: ConstVector::<i32>::new(),
                            debug_sidetable: std::ptr::null_mut::<
                                unique_ptr<DebugSideTable, default_delete<DebugSideTable>>,
                            >(),
                            max_steps: std::ptr::null_mut::<i32>(),
                            deopt_info_bytecode_offset: u32::MAX,
                            deopt_location_kind: LocationKindForDeopt::None,
                        };
                        // We do not use the debug side table, we only (optionally) pass it to
                        // cover different code paths in Liftoff for testing.
                        rt::scoped!(unique_ptr<DebugSideTable, default_delete<DebugSideTable>>, unused_debug_sidetable = unique_ptr::<DebugSideTable, default_delete<DebugSideTable>>::new());
                        if declared_index < 32
                            && (V8_FLAGS.wasm_debug_mask_for_testing.to_i32()
                                & 1i32.wrapping_shl(declared_index as u32))
                                != 0
                        {
                            options.debug_sidetable = &raw mut unused_debug_sidetable;
                            if matches!((*this).for_debugging, ForDebugging::NotForDebugging) {
                                options.for_debugging = ForDebugging::ForDebugging;
                            }
                        }
                        if V8_FLAGS.wasm_code_coverage.to_bool()
                            && matches!(options.for_debugging, ForDebugging::NotForDebugging)
                        {
                            options.for_debugging = ForDebugging::ForDebugging;
                        }
                        {
                            rt::temp!(t, WasmCompilationResult);
                            execute_liftoff_compilation(t.p(), env, &raw const func_body, &raw const options);
                            WasmCompilationResult::assign_move(ret, t.live());
                        }
                        if WasmCompilationResult::succeeded(ret) {
                            break 'switch;
                        }
                    }
                    // If --liftoff-only, do not fall back to turbofan, even if compilation
                    // failed.
                    if V8_FLAGS.liftoff_only.to_bool() {
                        break 'switch;
                    }
                    // If Liftoff failed, fall back to TurboFan.
                    // TODO(wasm): We could actually stop or remove the tiering unit for this
                    // function to avoid compiling it twice with TurboFan.
                }
                rt::scoped!(WasmCompilationData, data = WasmCompilationData::new(&raw const func_body));
                data.func_index = (*this).func_index;
                data.wire_bytes_storage = wire_bytes_storage;
                data.validate_callees = (*this).validation;
                {
                    rt::temp!(t, WasmCompilationResult);
                    execute_turboshaft_wasm_compilation(t.p(), env, &raw mut data, detected, counter_updates);
                    WasmCompilationResult::assign_move(ret, t.live());
                }
                // In exceptional cases it can happen that compilation requests for
                // debugging end up being executed by Turbofan, e.g. if Liftoff bails out
                // because of unsupported features or the --wasm-tier-mask-for-testing is
                // set. In that case we set the for_debugging field for the TurboFan
                // result to match the requested for_debugging.
                (*ret).for_debugging = (*this).for_debugging;
            }
        }
        DelayedCounterUpdates::add_increment(
            counter_updates,
            rt::MemberFn::new(Counters::wasm_generated_code_size as unsafe fn(*mut Counters) -> *mut StatsCounter),
            (*ret).code_desc.instr_size,
        );
        DelayedCounterUpdates::add_increment(
            counter_updates,
            rt::MemberFn::new(Counters::wasm_reloc_size as unsafe fn(*mut Counters) -> *mut StatsCounter),
            (*ret).code_desc.reloc_size,
        );
        DelayedCounterUpdates::add_increment(
            counter_updates,
            rt::MemberFn::new(Counters::wasm_deopt_data_size as unsafe fn(*mut Counters) -> *mut StatsCounter),
            <UniqueArray<u8>>::size(&raw const (*ret).deopt_data) as i32,
        );
        (*ret).func_index = (*this).func_index;
        if compile_timer.is_started() {
            let compile_time = ElapsedTimer::elapsed(&raw const compile_timer);
            if rt::ptr_diff(func_body.end, func_body.start) >= (100 * KB) as isize {
                let huge_size_histogram: rt::MemberFn = rt::MemberFn::new(
                    Counters::wasm_wasm_huge_function_size_bytes as unsafe fn(*mut Counters) -> *mut Histogram,
                );
                DelayedCounterUpdates::add_sample(
                    counter_updates,
                    huge_size_histogram,
                    rt::ptr_diff(func_body.end, func_body.start) as i32,
                );
                DelayedCounterUpdates::add_timed_sample(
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
            DelayedCounterUpdates::add_timed_sample(counter_updates, compile_time_histogram, compile_time);
        }
        core::mem::forget(_result);
    }

    pub unsafe fn compile_wasm_function(
        native_module: *mut NativeModule,
        detected: *mut WasmDetectedFeatures,
        function: *const WasmFunction,
        tier: ExecutionTier,
    ) {
        ModuleWireBytes::new(NativeModule::wire_bytes(native_module));
        let mut unit = Self::new((*function).func_index as i32, tier, ForDebugging::NotForDebugging, ALREADY_VALIDATED);
        rt::scoped!(CompilationEnv, env = CompilationEnv::for_module(native_module));
        rt::object!(
            WasmCompilationResult,
            result = Self::execute_compilation(
                &raw mut unit,
                &raw mut env,
                rt::scoped(CompilationState::get_wire_bytes_storage(NativeModule::compilation_state(native_module)))
                    .0
                    .get(),
                NativeModule::counter_updates(native_module),
                detected
            )
        );
        if WasmCompilationResult::succeeded(result) {
            rt::object!(code_ref_scope = WasmCodeRefScope::construct());
            NativeModule::publish_code(native_module, NativeModule::add_compiled_code(native_module, result));
        } else {
            CompilationState::set_error(NativeModule::compilation_state(native_module));
        }
    }
}

impl JSToWasmWrapperCompilationUnit {
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, sig: *const CanonicalSig) {
        (*this).isolate = isolate;
        (*this).sig = sig;
        (*this).job = if FlagValues::WASM_JITLESS.to_bool() {
            unique_ptr::<OptimizedCompilationJob, default_delete<OptimizedCompilationJob>>::from_mutrtcvoid(
                std::ptr::null_mut::<rt::c_void>(),
            )
        } else {
            new_js_to_wasm_compilation_job(isolate, sig)
        };
        if !FlagValues::WASM_JITLESS.to_bool() {
            let info = TurboshaftCompilationJob::compilation_info((*this).job.get() as *const TurboshaftCompilationJob);
            if OptimizedCompilationInfo::trace_turbo_graph(info) {
                // Make sure that code tracer is initialized on the main thread if tracing
                // is enabled.
                Isolate::get_code_tracer(isolate);
            }
        }
    }

    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<OptimizedCompilationJob, default_delete<OptimizedCompilationJob>>::destroy::<(), (), ()>(
            &raw mut (*this).job,
        );
    }

    pub unsafe fn execute(this: *mut Self) {
        if !FlagValues::WASM_JITLESS.to_bool() {
            let status = OptimizedCompilationJob::execute_job(
                (*this).job.arrow(),
                std::ptr::null_mut::<RuntimeCallStats>(),
                std::ptr::null_mut::<LocalIsolate>(),
            );
            let _cmp = cmp_eq_impl_compilation_job_status(status, CompilationJobStatus::SUCCEEDED);
            rt::check!(_cmp, v8_fatal, c"status == CompilationJob::SUCCEEDED");
        }
    }

    pub unsafe fn finalize(this: *mut Self) -> DirectHandle<Code> {
        let status = OptimizedCompilationJob::finalize_job((*this).job.arrow(), (*this).isolate);
        let _cmp = cmp_eq_impl_compilation_job_status(status, CompilationJobStatus::SUCCEEDED);
        rt::check!(_cmp, v8_fatal, c"status == CompilationJob::SUCCEEDED");
        let info = TurboshaftCompilationJob::compilation_info((*this).job.get() as *const TurboshaftCompilationJob);
        let code = DirectHandle::<Code>::from_handle(OptimizedCompilationInfo::code(info));
        if Isolate::is_logging_code_creation((*this).isolate) {
            let name = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
                Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
                rt::scoped(OptimizedCompilationInfo::get_debug_name(info)).0.get(),
                AllocationType::Young,
            ));
            Logger::code_create_event_name(
                Isolate::logger((*this).isolate),
                CodeTag::Stub,
                cast::<DirectHandle<Code>, DirectHandle<AbstractCode>, AbstractCode, Code>(code),
                DirectHandle::<Name>::from_direct_handle(name),
            );
        }
        // Install the compiled wrapper in the cache now.
        WasmExportWrapperCache::put((*this).isolate, CanonicalSig::index((*this).sig), code);
        let counters = Isolate::counters((*this).isolate);
        StatsCounter::increment(
            Counters::wasm_generated_code_size(counters),
            Code::body_size(code.arrow().arrow().arrow()),
        );
        StatsCounter::increment(
            Counters::wasm_reloc_size(counters),
            Code::relocation_size(code.arrow().arrow().arrow()),
        );
        StatsCounter::increment(Counters::wasm_compiled_export_wrapper(counters), 1);
        code
    }

    /// Run a compilation unit synchronously.
    pub unsafe fn compile_js_to_wasm_wrapper(isolate: *mut Isolate, sig: *const CanonicalSig) -> DirectHandle<Code> {
        // Run the compilation unit synchronously.
        rt::object!(unit = Self::construct(isolate, sig));
        Self::execute(unit);
        Self::finalize(unit)
    }
}
