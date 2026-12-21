// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/function-compiler.cc, src/wasm/function-compiler.h

use std::marker::PhantomData;
use crate::include::v8_internal::KB;
use crate::lib::memory::{NewWithIsolateAndState, default_delete, unique_ptr};
use crate::lib::utility::make_pair;
use crate::lib::vector::VectorU32PairWellKnownImport;
use crate::src::base::logging::{unreachable, v8_fatal};
use crate::src::base::platform::elapsed_timer::ElapsedTimer;
use crate::src::base::platform::time::TimeTicks;
use crate::src::base::strong_alias::{Validation, eq};
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::vector::Vector;
use crate::src::codegen::assembler::AssemblerBuffer;
use crate::src::codegen::code_desc::CodeDesc;
use crate::src::codegen::compiler::{CompilationJobStatus, OptimizedCompilationJob};
use crate::src::common::globals::{AllocationType, SYSTEM_POINTER_SIZE};
use crate::src::compiler::turboshaft::wasm_turboshaft_compiler::{
    TurboshaftCompilationJob, execute_turboshaft_wasm_compilation,
};
use crate::src::compiler::wasm_compiler::{WasmCompilationData, new_js_to_wasm_compilation_job};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles::DirectHandle;
use crate::src::logging::code_events::CodeTag;
use crate::src::logging::counters::{Counters, DelayedCounterUpdates, Histogram, StatsCounter, TimedHistogram};
use crate::src::objects::abstract_code::AbstractCode;
use crate::src::objects::casting::cast;
use crate::src::objects::code::Code;
use crate::src::objects::name::Name;
use crate::src::objects::string::String;
use crate::src::utils::utils::printf;
use crate::src::wasm::baseline::liftoff_bailout_reasons::LiftoffBailoutReason;
use crate::src::wasm::baseline::liftoff_compiler::{LiftoffOptions, LocationKindForDeopt, execute_liftoff_compilation};
use crate::src::wasm::compilation_environment::{CompilationEnv, WireBytesStorage};
use crate::src::wasm::function_body_decoder::{FunctionBody, validate_function_body};
use crate::src::wasm::value_type::CanonicalSig;
use crate::src::wasm::wasm_code_manager::{NativeModule, WasmCodeRefScope};
use crate::src::wasm::wasm_constants::ANONYMOUS_FUNC_INDEX;
use crate::src::wasm::wasm_debug::DebugSideTable;
use crate::src::wasm::wasm_deopt_data::LiftoffFrameDescriptionForDeopt;
use crate::src::wasm::wasm_engine::get_wasm_engine;
use crate::src::wasm::wasm_export_wrapper_cache::WasmExportWrapperCache;
use crate::src::wasm::wasm_features::WasmDetectedFeatures;
use crate::src::wasm::wasm_module::{ModuleWireBytes, WasmFunction, declared_function_index};
use crate::src::wasm::wasm_opcodes::is_js_compatible_signature;
use crate::src::wasm::wasm_result::VoidResult;
use crate::src::wasm::wasm_tier::{ExecutionTier, ForDebugging, execution_tier_to_string};
use crate::src::wasm::well_known_imports::WellKnownImport;
use crate::src::zone::zone::Zone;
use rt::{Place as _, Ptr, Text as _};

pub const ALREADY_VALIDATED: Validation = Validation { value: false, _of: PhantomData };

pub const MUST_VALIDATE: Validation = Validation { value: true, _of: PhantomData };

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
    pub unsafe fn destroy(&self) { self.imports.destroy(); }

    #[inline]
    pub unsafe fn new() -> Self { Self { imports: VectorU32PairWellKnownImport::new() } }

    #[inline]
    pub unsafe fn record_assumption(&self, func_index: u32, status: WellKnownImport) {
        self.imports.push_back_move(make_pair::<Ptr<u32>, Ptr<WellKnownImport>, _, _, u32, WellKnownImport>(
            func_index, status,
        ));
    }

    #[inline]
    pub unsafe fn import_statuses(&self) -> Ptr<VectorU32PairWellKnownImport> { self.imports.p() }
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
    pub unsafe fn destroy(&self) {
        self.liftoff_frame_descriptions.destroy::<(), (), (), ()>();
        self.assumptions.destroy::<(), (), (), ()>();
        self.effect_handlers.destroy();
        self.deopt_data.destroy();
        self.trapping_instructions_data.destroy();
        self.inlining_positions.destroy();
        self.source_positions.destroy();
        self.instr_buffer.destroy::<(), (), (), ()>();
    }
}

#[repr(i8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum WasmCompilationResultKind {
    Function,
    WasmToJsWrapper,
    StackEntryWrapper,
}

impl WasmCompilationResult {
    #[inline]
    pub unsafe fn construct(&self) {
        self.m().code_desc = CodeDesc::new();
        self.m().instr_buffer = unique_ptr::<AssemblerBuffer, default_delete<AssemblerBuffer>>::new();
        self.m().frame_slot_count = 0;
        self.m().ool_spill_count = 0;
        self.m().tagged_parameter_slots = 0;
        self.m().source_positions = UniqueArray::<u8>::new();
        self.m().inlining_positions = UniqueArray::<u8>::new();
        self.m().trapping_instructions_data = UniqueArray::<u8>::new();
        self.m().deopt_data = UniqueArray::<u8>::new();
        self.m().effect_handlers = UniqueArray::<u8>::new();
        self.m().assumptions = unique_ptr::<AssumptionsJournal, default_delete<AssumptionsJournal>>::new();
        self.m().liftoff_frame_descriptions =
            unique_ptr::<LiftoffFrameDescriptionForDeopt, default_delete<LiftoffFrameDescriptionForDeopt>>::new();
        self.m().func_index = ANONYMOUS_FUNC_INDEX;
        self.m().result_tier = ExecutionTier::None;
        self.m().kind = WasmCompilationResultKind::Function;
        self.m().for_debugging = ForDebugging::NotForDebugging;
        self.m().frame_has_feedback_slot = false;
        self.m().bailout_reason = LiftoffBailoutReason::NoReason;
    }

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        self.m().code_desc = other.code_desc;
        self.m().instr_buffer = unique_ptr::new_move(other.instr_buffer.p());
        self.m().frame_slot_count = other.frame_slot_count;
        self.m().ool_spill_count = other.ool_spill_count;
        self.m().tagged_parameter_slots = other.tagged_parameter_slots;
        self.source_positions.construct(other.source_positions.p());
        self.inlining_positions.construct(other.inlining_positions.p());
        self.trapping_instructions_data.construct(other.trapping_instructions_data.p());
        self.deopt_data.construct(other.deopt_data.p());
        self.effect_handlers.construct(other.effect_handlers.p());
        self.m().assumptions = unique_ptr::new_move(other.assumptions.p());
        self.m().liftoff_frame_descriptions = unique_ptr::new_move(other.liftoff_frame_descriptions.p());
        self.m().func_index = other.func_index;
        self.m().result_tier = other.result_tier;
        self.m().kind = other.kind;
        self.m().for_debugging = other.for_debugging;
        self.m().frame_has_feedback_slot = other.frame_has_feedback_slot;
        self.m().bailout_reason = other.bailout_reason;
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.m().code_desc = other.code_desc;
        self.instr_buffer.assign_move::<(), (), ()>(other.instr_buffer.p());
        self.m().frame_slot_count = other.frame_slot_count;
        self.m().ool_spill_count = other.ool_spill_count;
        self.m().tagged_parameter_slots = other.tagged_parameter_slots;
        self.source_positions.assign(other.source_positions.p());
        self.inlining_positions.assign(other.inlining_positions.p());
        self.trapping_instructions_data.assign(other.trapping_instructions_data.p());
        self.deopt_data.assign(other.deopt_data.p());
        self.effect_handlers.assign(other.effect_handlers.p());
        self.assumptions.assign_move::<(), (), ()>(other.assumptions.p());
        self.liftoff_frame_descriptions.assign_move::<(), (), ()>(other.liftoff_frame_descriptions.p());
        self.m().func_index = other.func_index;
        self.m().result_tier = other.result_tier;
        self.m().kind = other.kind;
        self.m().for_debugging = other.for_debugging;
        self.m().frame_has_feedback_slot = other.frame_has_feedback_slot;
        self.m().bailout_reason = other.bailout_reason;
        self.p()
    }

    #[inline]
    pub unsafe fn succeeded(&self) -> bool { !self.code_desc.buffer.is_null() }

    #[inline]
    pub unsafe fn failed(&self) -> bool { !self.succeeded() }
}

impl rt::Destroy for WasmCompilationResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmCompilationResult) { WasmCompilationResult::destroy(&*this) }
}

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
    pub unsafe fn assign(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.m().func_index = other.func_index;
        self.m().tier = other.tier;
        self.m().for_debugging = other.for_debugging;
        self.m().validation = other.validation;
        self.p()
    }

    #[inline]
    // DCHECK_IMPLIES(for_debugging != ForDebugging::NotForDebugging, tier == ExecutionTier::Liftoff);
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
    pub isolate: Ptr<Isolate>,
    pub sig: Ptr<CanonicalSig>,
    pub job: unique_ptr<OptimizedCompilationJob, default_delete<OptimizedCompilationJob>>,
}

impl rt::Destroy for JSToWasmWrapperCompilationUnit {
    #[inline(always)]
    unsafe fn destroy(this: *mut JSToWasmWrapperCompilationUnit) { JSToWasmWrapperCompilationUnit::destroy(&*this) }
}

#[inline]
pub unsafe fn can_use_generic_js_to_wasm_wrapper(sig: Ptr<CanonicalSig>) -> bool {
    V8_FLAGS.wasm_generic_wrapper.to_value() && is_js_compatible_signature(sig)
}

impl WasmCompilationUnit {
    pub unsafe fn execute_compilation(
        &self,
        ret: Ptr<WasmCompilationResult>,
        env: Ptr<CompilationEnv>,
        wire_bytes_storage: Ptr<WireBytesStorage>,
        counter_updates: Ptr<DelayedCounterUpdates>,
        detected: Ptr<WasmDetectedFeatures>,
    ) {
        rt::dcheck!(self.func_index >= env.module.num_imported_functions as i32);
        let func = env.module.functions.index(self.func_index as usize);
        let code = wire_bytes_storage.get_code(func.code);
        let func_body = FunctionBody::new(func.sig, func.code.offset(), code.begin(), code.end());
        let compile_timer = ElapsedTimer::new();
        if TimeTicks::is_high_resolution() {
            compile_timer.start();
        }
        if FlagValues::TRACE_WASM_COMPILER.to_value() {
            printf(
                c"Compiling wasm function %d with %s\n".p(),
                rt::va!(self.func_index, execution_tier_to_string(self.tier)),
            );
        }
        // When we compile functions while streaming a module, we let the compile
        // task also take care of validation. See {decode_wasm_module} for an overview.
        // In the rare case when we create both a Liftoff and a Turbofan compilation
        // task up front, we currently validate twice; this is not expected to occur
        // in production.
        if eq(self.validation, MUST_VALIDATE) {
            rt::object!(validation_zone = Zone::construct(get_wasm_engine().allocator(), c"ExecuteCompilation".p()));
            if {
                rt::object!(
                    VoidResult,
                    t = validate_function_body(
                        validation_zone,
                        env.enabled_features,
                        env.module,
                        detected,
                        func_body.p()
                    )
                );
                t.failed()
            } {
                ret.construct();
                return;
            }
        }
        ret.construct();
        let _result = rt::guard(ret);
        let declared_index = declared_function_index(env.module, self.func_index);
        let on = self.tier;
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
                    if V8_FLAGS.wasm_tier_mask_for_testing.to_value() != 0
                        && !V8_FLAGS.wasm_generate_compilation_hints.to_value()
                        && !V8_FLAGS.trace_wasm_generate_compilation_hints.to_value()
                    {
                        let must_use_liftoff = V8_FLAGS.liftoff_only.to_value()
                            || !matches!(self.for_debugging, ForDebugging::NotForDebugging);
                        let tiering_requested = declared_index < 32
                            && (V8_FLAGS.wasm_tier_mask_for_testing.to_value()
                                & 1i32.wrapping_shl(declared_index as u32))
                                != 0;
                        if !must_use_liftoff && tiering_requested {
                            try_liftoff = false;
                        }
                    }
                    if try_liftoff {
                        let mut options = LiftoffOptions {
                            func_index: self.func_index,
                            for_debugging: self.for_debugging,
                            counter_updates,
                            detected_features: detected,
                            breakpoints: Vector::new(),
                            dead_breakpoints: Vector::new(),
                            debug_sidetable: Ptr::null(),
                            max_steps: Ptr::null(),
                            deopt_info_bytecode_offset: u32::MAX,
                            deopt_location_kind: LocationKindForDeopt::None,
                        };
                        // We do not use the debug side table, we only (optionally) pass it to
                        // cover different code paths in Liftoff for testing.
                        rt::scoped!(unique_ptr<DebugSideTable, default_delete<DebugSideTable>>, unused_debug_sidetable = unique_ptr::<DebugSideTable, default_delete<DebugSideTable>>::new());
                        if declared_index < 32
                            && (V8_FLAGS.wasm_debug_mask_for_testing.to_value()
                                & 1i32.wrapping_shl(declared_index as u32))
                                != 0
                        {
                            options.debug_sidetable = unused_debug_sidetable.p();
                            if matches!(self.for_debugging, ForDebugging::NotForDebugging) {
                                options.for_debugging = ForDebugging::ForDebugging;
                            }
                        }
                        if V8_FLAGS.wasm_code_coverage.to_value()
                            && matches!(options.for_debugging, ForDebugging::NotForDebugging)
                        {
                            options.for_debugging = ForDebugging::ForDebugging;
                        }
                        {
                            rt::object!(
                                WasmCompilationResult,
                                t = execute_liftoff_compilation(env, func_body.p(), options.p())
                            );
                            ret.assign_move(t);
                        }
                        if ret.succeeded() {
                            break 'switch;
                        }
                    }
                    // If --liftoff-only, do not fall back to turbofan, even if compilation
                    // failed.
                    if V8_FLAGS.liftoff_only.to_value() {
                        break 'switch;
                    }
                    // If Liftoff failed, fall back to TurboFan.
                    // TODO(wasm): We could actually stop or remove the tiering unit for this
                    // function to avoid compiling it twice with TurboFan.
                }
                rt::scoped!(WasmCompilationData, data = WasmCompilationData::new(func_body.p()));
                data.func_index = self.func_index;
                data.wire_bytes_storage = wire_bytes_storage;
                data.validate_callees = self.validation;
                {
                    rt::object!(
                        WasmCompilationResult,
                        t = execute_turboshaft_wasm_compilation(env, data.p(), detected, counter_updates)
                    );
                    ret.assign_move(t);
                }
                // In exceptional cases it can happen that compilation requests for
                // debugging end up being executed by Turbofan, e.g. if Liftoff bails out
                // because of unsupported features or the --wasm-tier-mask-for-testing is
                // set. In that case we set the for_debugging field for the TurboFan
                // result to match the requested for_debugging.
                ret.m().for_debugging = self.for_debugging;
            }
        }
        // DCHECK(result.succeeded());
        counter_updates.add_increment(
            rt::MemberFn::new(
                Counters::wasm_generated_code_size_plain as unsafe fn(*mut Counters) -> *mut StatsCounter,
            ),
            ret.code_desc.instr_size,
        );
        counter_updates.add_increment(
            rt::MemberFn::new(Counters::wasm_reloc_size_plain as unsafe fn(*mut Counters) -> *mut StatsCounter),
            ret.code_desc.reloc_size,
        );
        counter_updates.add_increment(
            rt::MemberFn::new(Counters::wasm_deopt_data_size_plain as unsafe fn(*mut Counters) -> *mut StatsCounter),
            ret.deopt_data.size() as i32,
        );
        ret.m().func_index = self.func_index;
        if compile_timer.is_started() {
            let compile_time = compile_timer.elapsed();
            if rt::ptr_diff(func_body.end, func_body.start) >= (100 * KB) as isize {
                let huge_size_histogram: rt::MemberFn = rt::MemberFn::new(
                    Counters::wasm_wasm_huge_function_size_bytes_plain as unsafe fn(*mut Counters) -> *mut Histogram,
                );
                counter_updates.add_sample(huge_size_histogram, rt::ptr_diff(func_body.end, func_body.start) as i32);
                counter_updates.add_timed_sample(
                    rt::MemberFn::new(
                        Counters::wasm_compile_huge_function_time_plain
                            as unsafe fn(*mut Counters) -> *mut TimedHistogram,
                    ),
                    compile_time,
                );
            }
            let compile_time_histogram: rt::MemberFn = rt::MemberFn::new(
                Counters::wasm_compile_wasm_function_time_plain as unsafe fn(*mut Counters) -> *mut TimedHistogram,
            );
            counter_updates.add_timed_sample(compile_time_histogram, compile_time);
        }
        core::mem::forget(_result);
    }

    pub unsafe fn compile_wasm_function(
        native_module: Ptr<NativeModule>,
        detected: Ptr<WasmDetectedFeatures>,
        function: Ptr<WasmFunction>,
        tier: ExecutionTier,
    ) {
        ModuleWireBytes::new(native_module.wire_bytes());
        rt::dcheck!(native_module.num_imported_functions() <= function.func_index);
        rt::dcheck!(function.func_index < native_module.num_functions());
        let unit = Self::new(function.func_index as i32, tier, ForDebugging::NotForDebugging, ALREADY_VALIDATED);
        rt::scoped!(CompilationEnv, env = CompilationEnv::for_module(native_module));
        rt::object!(
            WasmCompilationResult,
            result = unit.execute_compilation(
                env.p(),
                rt::scoped(native_module.compilation_state().get_wire_bytes_storage()).0.get(),
                native_module.counter_updates(),
                detected
            )
        );
        if result.succeeded() {
            rt::object!(code_ref_scope = WasmCodeRefScope::construct());
            native_module.publish_code(native_module.add_compiled_code(result));
        } else {
            native_module.compilation_state().set_error();
        }
    }
}

impl JSToWasmWrapperCompilationUnit {
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, sig: Ptr<CanonicalSig>) {
        self.m().isolate = isolate;
        self.m().sig = sig;
        self.m().job = if FlagValues::WASM_JITLESS.to_value() {
            unique_ptr::<OptimizedCompilationJob, default_delete<OptimizedCompilationJob>>::from_ptrrtcvoid(Ptr::null())
        } else {
            new_js_to_wasm_compilation_job(isolate, sig)
        };
        if !FlagValues::WASM_JITLESS.to_value() {
            let info = self.job.get().cast::<TurboshaftCompilationJob>().compilation_info();
            if info.trace_turbo_graph() {
                // Make sure that code tracer is initialized on the main thread if tracing
                // is enabled.
                isolate.get_code_tracer();
            }
        }
    }

    pub unsafe fn destroy(&self) { self.job.destroy::<(), (), (), ()>(); }

    pub unsafe fn execute(&self) {
        if !FlagValues::WASM_JITLESS.to_value() {
            let status = self.job.execute_job(Ptr::null(), Ptr::null());
            let _cmp = matches!(status, CompilationJobStatus::SUCCEEDED);
            rt::check!(_cmp, v8_fatal, c"status == CompilationJob::SUCCEEDED");
        }
    }

    pub unsafe fn finalize(&self) -> DirectHandle<Code> {
        let status = self.job.finalize_job(self.isolate);
        let _cmp = matches!(status, CompilationJobStatus::SUCCEEDED);
        rt::check!(_cmp, v8_fatal, c"status == CompilationJob::SUCCEEDED");
        let info = self.job.get().cast::<TurboshaftCompilationJob>().compilation_info();
        let code = <DirectHandle<Code>>::from_handle(info.code());
        if self.isolate.is_logging_code_creation() {
            let name = <DirectHandle<String>>::from_handle(
                self.isolate
                    .factory()
                    .new_string_from_ascii_checked(rt::scoped(info.get_debug_name()).0.get(), AllocationType::Young),
            );
            self.isolate.logger().code_create_event_name(
                CodeTag::Stub,
                cast::<AbstractCode, Code, _, DirectHandle<AbstractCode>>(code),
                <DirectHandle<Name>>::from_direct_handle(name),
            );
        }
        // Install the compiled wrapper in the cache now.
        WasmExportWrapperCache::put(self.isolate, self.sig.index(), code);
        let counters = self.isolate.counters();
        counters.wasm_generated_code_size().increment(code.body_size());
        counters.wasm_reloc_size().increment(code.relocation_size());
        counters.wasm_compiled_export_wrapper().increment(1);
        code
    }

    /// Run a compilation unit synchronously.
    pub unsafe fn compile_js_to_wasm_wrapper(isolate: Ptr<Isolate>, sig: Ptr<CanonicalSig>) -> DirectHandle<Code> {
        // Run the compilation unit synchronously.
        rt::object!(unit = Self::construct(isolate, sig));
        unit.execute();
        unit.finalize()
    }
}
