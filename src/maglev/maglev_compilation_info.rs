// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-compilation-info.cc, src/maglev/maglev-compilation-info.h

use crate::include::v8_internal::is64;
use crate::lib::memory::{default_delete, make_unique, unique_ptr};
use crate::lib::optional::{
    NULLOPT, OptionalStringBasicString, OptionalZone, __optional_destruct_base, __optional_storage_base, optional_2,
};
use crate::lib::string::string;
use crate::lib::utility::IN_PLACE;
use crate::src::common::globals::RELAXED_LOAD;
use crate::src::compiler::js_heap_broker::{JSHeapBroker, make_ref};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles::{DirectHandle, Handle_2};
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::handles::persistent_handles::{PersistentHandles, PersistentHandlesScope};
use crate::src::maglev::maglev_code_generator::MaglevCodeGenerator;
use crate::src::maglev::maglev_compilation_unit::MaglevCompilationUnit;
use crate::src::maglev::maglev_graph_labeller::MaglevGraphLabeller;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::contexts::NativeContext;
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::tagged::Tagged;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::utils::address_map::RootIndexMap;
use crate::src::utils::identity_map::CanonicalHandlesMap;
use crate::src::utils::utils::BytecodeOffset;
use crate::src::zone::zone::{Zone, ZoneAllocationPolicy};
use rt::{Place as _, Ptr, Text as _};

#[inline]
pub unsafe fn flags_might_enable_maglev_tracing() -> bool {
    FlagValues::CODE_COMMENTS.to_value()
        || V8_FLAGS.print_maglev_code.to_value()
        || V8_FLAGS.print_maglev_graph.to_value()
        || V8_FLAGS.print_maglev_graphs.to_value()
        || V8_FLAGS.trace_maglev_escape_analysis.to_value()
        || V8_FLAGS.trace_maglev_graph_building.to_value()
        || V8_FLAGS.trace_maglev_inlining.to_value()
        || V8_FLAGS.trace_turbo_inlining.to_value()
        || V8_FLAGS.trace_maglev_phi_untagging.to_value()
        || V8_FLAGS.trace_maglev_regalloc.to_value()
        || V8_FLAGS.trace_maglev_truncation.to_value()
        || V8_FLAGS.trace_maglev_kna.to_value()
        || V8_FLAGS.trace_maglev_graph_optimizer.to_value()
        || V8_FLAGS.trace_maglev_kna_processor.to_value()
        || V8_FLAGS.turbolev_trace_loop_peeling.to_value()
        || V8_FLAGS.trace_turbolev_escape_analysis.to_value()
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilationFlags {
    /// If the feedback suggests that the result of an addition will be a safe
    /// integer (where Float64 can represent integers exactly), then we can
    /// speculate its range. During the truncation pass:
    ///
    /// 1. If Float64SpeculateSafeAdd CANNOT be truncated to Int32 (i.e., its
    ///    result is used as a Float64 or Tagged value), it's lowered to a
    ///    standard Float64Add.
    /// 2. If it CAN be truncated to Int32, we check if we should speculate:
    ///    - If the result is already known to be a safe integer (via range
    ///      analysis), we lower it to Int32Add (non-speculative).
    ///    - If we decide to speculate (e.g., at least one input is already a safe
    ///      integer or a Phi), we insert speculative truncations for the inputs
    ///      (which may eager deopt if an input isn't a safe integer) and
    ///      lower to Int32Add.
    ///    - Otherwise, we fall back to Float64Add.
    pub can_speculative_additive_safe_int: bool,
    pub trace_inlining: bool,
    pub trace_loop_peeling: bool,
    pub trace_escape_analysis: bool,
    pub is_non_eager_inlining_enabled: bool,
    pub is_inline_api_calls_enabled: bool,
    pub enable_truncated_int32_phis: bool,
    pub max_eager_inlined_bytecode: i32,
    pub max_inlined_bytecode_size: i32,
    pub max_inlined_bytecode_size_small: i32,
    pub max_inlined_bytecode_size_small_with_heapnum_in_out: i32,
    pub max_inlined_bytecode_size_cumulative: i32,
    pub max_inlined_bytecode_size_small_total: i32,
    pub max_inline_depth: i32,
    pub max_inline_depth_small: i32,
    pub max_inlined_recursion_depth: i32,
    pub min_inlining_frequency: f64,
    pub min_inlining_frequency_per_byte: f64,
}

impl CompilationFlags {
    #[inline]
    pub unsafe fn for_maglev() -> Self {
        // can_speculative_additive_safe_int
        // trace_loop_peeling
        // trace_escape_analysis
        // enable_truncated_int32_phis
        // max_inlined_recursion_depth
        // min_inlining_frequency_per_byte
        Self {
            can_speculative_additive_safe_int: false,
            trace_inlining: V8_FLAGS.trace_maglev_inlining.to_value(),
            trace_loop_peeling: false,
            trace_escape_analysis: false,
            is_non_eager_inlining_enabled: V8_FLAGS.maglev_non_eager_inlining.to_value(),
            is_inline_api_calls_enabled: V8_FLAGS.maglev_inline_api_calls.to_value(),
            enable_truncated_int32_phis: false,
            max_eager_inlined_bytecode: V8_FLAGS.max_maglev_eager_inlined_bytecode_size.to_value(),
            max_inlined_bytecode_size: V8_FLAGS.max_maglev_inlined_bytecode_size.to_value(),
            max_inlined_bytecode_size_small: V8_FLAGS.max_maglev_inlined_bytecode_size_small.to_value(),
            max_inlined_bytecode_size_small_with_heapnum_in_out: V8_FLAGS
                .max_maglev_inlined_bytecode_size_small_with_heapnum_in_out
                .to_value(),
            max_inlined_bytecode_size_cumulative: V8_FLAGS.max_maglev_inlined_bytecode_size_cumulative.to_value(),
            max_inlined_bytecode_size_small_total: V8_FLAGS.max_maglev_inlined_bytecode_size_small_total.to_value(),
            max_inline_depth: V8_FLAGS.max_maglev_inline_depth.to_value(),
            max_inline_depth_small: V8_FLAGS.max_maglev_hard_inline_depth.to_value(),
            max_inlined_recursion_depth: 0,
            min_inlining_frequency: V8_FLAGS.min_maglev_inlining_frequency.to_value(),
            min_inlining_frequency_per_byte: 0.0,
        }
    }

    #[inline]
    pub unsafe fn for_turbolev() -> Self {
        // can_speculative_additive_safe_int
        // TODO(victorgomes): Inline API calls are still not supported by
        // Turbolev.
        // is_inline_api_calls_enabled
        Self {
            can_speculative_additive_safe_int: is64()
                && V8_FLAGS.turbolev_additive_safe_int_feedback.to_value()
                && V8_FLAGS.turbolev_non_eager_inlining.to_value(),
            trace_inlining: V8_FLAGS.trace_turbo_inlining.to_value(),
            trace_loop_peeling: V8_FLAGS.turbolev_trace_loop_peeling.to_value(),
            trace_escape_analysis: V8_FLAGS.trace_turbolev_escape_analysis.to_value(),
            is_non_eager_inlining_enabled: V8_FLAGS.turbolev_non_eager_inlining.to_value(),
            is_inline_api_calls_enabled: false,
            enable_truncated_int32_phis: V8_FLAGS.turbolev_truncated_int32_phis.to_value(),
            max_eager_inlined_bytecode: V8_FLAGS.max_turbolev_eager_inlined_bytecode_size.to_value(),
            max_inlined_bytecode_size: V8_FLAGS.max_inlined_bytecode_size.to_value(),
            max_inlined_bytecode_size_small: V8_FLAGS.max_inlined_bytecode_size_small.to_value(),
            max_inlined_bytecode_size_small_with_heapnum_in_out: V8_FLAGS
                .max_inlined_bytecode_size_small_with_heapnum_in_out
                .to_value(),
            max_inlined_bytecode_size_cumulative: V8_FLAGS.max_inlined_bytecode_size_cumulative.to_value(),
            max_inlined_bytecode_size_small_total: V8_FLAGS.max_inlined_bytecode_size_small_total.to_value(),
            max_inline_depth: V8_FLAGS.max_turbolev_inline_depth.to_value(),
            max_inline_depth_small: V8_FLAGS.max_turbolev_inline_depth.to_value(),
            max_inlined_recursion_depth: V8_FLAGS.max_inlined_recursion_depth.to_value(),
            min_inlining_frequency: V8_FLAGS.min_inlining_frequency.to_value(),
            min_inlining_frequency_per_byte: V8_FLAGS.min_inlining_frequency_per_byte.to_value(),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevCompilationInfo {
    pub zone: OptionalZone,
    pub zone_ptr: Ptr<Zone>,
    pub broker: Ptr<JSHeapBroker>,
    /// Must be initialized late since it requires an initialized heap broker.
    pub toplevel_compilation_unit: Ptr<MaglevCompilationUnit>,
    pub toplevel_function: Handle_2<JSFunction>,
    /// Persistent handles from the start of the job until initialize_broker.
    pub pinned_shared: Handle_2<SharedFunctionInfo>,
    pub pinned_bytecode: Handle_2<BytecodeArray>,
    pub pinned_feedback_cell: Handle_2<FeedbackCell>,
    pub pinned_native_context: Handle_2<NativeContext>,
    /// Only for traces and GDB, and empty without them.
    pub function_name: string,
    pub code: Handle_2<Code>,
    pub osr_offset: BytecodeOffset,
    pub trace_id: u16,
    pub optimization_id: i32,
    /// True if this MaglevCompilationInfo owns its broker and false otherwise. In
    /// particular, when used as Turboshaft front-end, this will use Turboshaft's
    /// broker.
    pub owns_broker: bool,
    /// When this MaglevCompilationInfo is created to be used in Turboshaft's
    /// frontend, {is_turbolev} is true.
    pub is_turbolev: bool,
    /// True if some inlinees were skipped due to total size constraints.
    pub could_not_inline_all_candidates: bool,
    pub is_tracing_enabled: bool,
    pub trace_json_enabled: bool,
    pub graph_labeller: unique_ptr<MaglevGraphLabeller, default_delete<MaglevGraphLabeller>>,
    /// Produced off-thread during execute_job_impl.
    pub code_generator: unique_ptr<MaglevCodeGenerator, default_delete<MaglevCodeGenerator>>,
    pub flags: CompilationFlags,
    pub collect_source_positions: bool,
    /// If enabled, the generated code can rely on the function context to be a
    /// constant (known at compile-time). This opens new optimization
    /// opportunities, but prevents code sharing between different function
    /// contexts.
    pub specialize_to_function_context: bool,
    /// 1) Created together with this info.
    /// 2) Owned by MaglevCompilationInfo.
    /// 3) Owned by the broker's LocalHeap when entering the LocalHeapScope.
    /// 4) Back to MaglevCompilationInfo when exiting the LocalHeapScope.
    ///
    /// TODO(jgruber,v8:7700): Update this comment:
    ///
    /// In normal execution it gets destroyed when PipelineData gets destroyed.
    /// There is a special case in generate_code_for_testing where the JSHeapBroker
    /// will not be retired in that same method. In this case, we need to re-attach
    /// the PersistentHandles container to the JSHeapBroker.
    pub ph: unique_ptr<PersistentHandles, default_delete<PersistentHandles>>,
    /// Created together with the broker.
    pub canonical_handles: unique_ptr<CanonicalHandlesMap, default_delete<CanonicalHandlesMap>>,
}

impl MaglevCompilationInfo {
    #[inline]
    pub unsafe fn new_for_turbolev(
        isolate: Ptr<Isolate>,
        broker: Ptr<JSHeapBroker>,
        function: Handle_2<JSFunction>,
        shared: Handle_2<SharedFunctionInfo>,
        bytecode: Handle_2<BytecodeArray>,
        osr_offset: BytecodeOffset,
        specialize_to_function_context: bool,
        function_name: Ptr<string>,
    ) -> unique_ptr<Self, default_delete<Self>> {
        // Doesn't use make_unique due to the private ctor.
        let p = rt::operator_new(size_of::<Self>()).cast::<Self>();
        let a = optional_2::from_value_2(broker);
        let a_2 = optional_2::from_value_2(specialize_to_function_context);
        rt::scoped!(OptionalStringBasicString, t = OptionalStringBasicString::from_value(function_name));
        p.construct(
            isolate,
            function,
            osr_offset,
            a,
            a_2,
            /* is_turbolev= */ true,
            t.p(),
            MaybeHandle::from_handle(shared),
            MaybeHandle::from_handle(bytecode),
        );
        unique_ptr::with_ptr(p)
    }

    /// The broker and all that depends on it are missing until create_broker and
    /// initialize_broker have run.
    #[inline]
    pub unsafe fn new_without_broker(
        isolate: Ptr<Isolate>,
        function: Handle_2<JSFunction>,
        osr_offset: BytecodeOffset,
    ) -> unique_ptr<Self, default_delete<Self>> {
        // Doesn't use make_unique due to the private ctor.
        let p = rt::operator_new(size_of::<Self>()).cast::<Self>();
        let a = optional_2::<Ptr<JSHeapBroker>>::from_nullopt_t(NULLOPT);
        let a_2 = optional_2::<bool>::from_nullopt_t(NULLOPT);
        rt::scoped!(OptionalStringBasicString, t = OptionalStringBasicString::from_nullopt_t(NULLOPT));
        p.construct(isolate, function, osr_offset, a, a_2, false, t.p(), MaybeHandle::new(), MaybeHandle::new());
        unique_ptr::with_ptr(p)
    }

    #[inline]
    pub unsafe fn zone(&self) -> Ptr<Zone> { self.zone_ptr }

    #[inline]
    pub unsafe fn broker(&self) -> Ptr<JSHeapBroker> { self.broker }

    #[inline]
    pub unsafe fn toplevel_compilation_unit(&self) -> Ptr<MaglevCompilationUnit> { self.toplevel_compilation_unit }

    #[inline]
    pub unsafe fn toplevel_function(&self) -> Handle_2<JSFunction> { self.toplevel_function }

    #[inline]
    pub unsafe fn function_name(&self) -> Ptr<string> { self.function_name.p() }

    #[inline]
    pub unsafe fn toplevel_osr_offset(&self) -> BytecodeOffset { self.osr_offset }

    #[inline]
    pub unsafe fn toplevel_is_osr(&self) -> bool { self.osr_offset.ne(BytecodeOffset::none()) }

    #[inline]
    pub unsafe fn set_code(&self, code: Handle_2<Code>) {
        rt::dcheck!(self.code.base.is_null());
        self.m().code = code;
    }

    #[inline]
    pub unsafe fn get_code(&self) -> MaybeHandle<Code> { MaybeHandle::from_handle(self.code) }

    #[inline]
    pub unsafe fn is_turbolev(&self) -> bool { self.is_turbolev }

    #[inline]
    pub unsafe fn is_tracing_enabled(&self) -> bool { self.is_tracing_enabled }

    #[inline]
    pub unsafe fn trace_json_enabled(&self) -> bool { self.trace_json_enabled }

    #[inline]
    pub unsafe fn has_graph_labeller(&self) -> bool { self.graph_labeller.to_bool() }

    #[inline]
    // DCHECK(has_graph_labeller());
    pub unsafe fn graph_labeller(&self) -> Ptr<MaglevGraphLabeller> { self.graph_labeller.get() }

    #[inline]
    pub unsafe fn code_generator(&self) -> Ptr<MaglevCodeGenerator> { self.code_generator.get() }

    #[inline]
    pub unsafe fn collect_source_positions(&self) -> bool { self.collect_source_positions }

    #[inline]
    pub unsafe fn specialize_to_function_context(&self) -> bool { self.specialize_to_function_context }

    #[inline]
    pub unsafe fn flags(&self) -> Ptr<CompilationFlags> { self.flags.p() }

    #[inline]
    pub unsafe fn trace_id(&self) -> u16 { self.trace_id }

    #[inline]
    pub unsafe fn optimization_id(&self) -> i32 { self.optimization_id }

    #[inline]
    pub unsafe fn set_optimization_id(&self, id: i32) { self.m().optimization_id = id; }

    #[inline]
    pub unsafe fn could_not_inline_all_candidates(&self) -> bool { self.could_not_inline_all_candidates }

    #[inline]
    pub unsafe fn set_could_not_inline_all_candidates(&self) { self.m().could_not_inline_all_candidates = true; }

    /// Storing the raw pointer to the CanonicalHandlesMap is generally not safe.
    /// Use detach_canonical_handles() to transfer ownership instead.
    /// We explicitly allow the JSHeapBroker to store the raw pointer as it is
    /// guaranteed that the MaglevCompilationInfo's lifetime exceeds the lifetime
    /// of the broker.
    #[inline]
    pub unsafe fn canonical_handles(&self) -> Ptr<CanonicalHandlesMap> { self.canonical_handles.get() }
}

pub static MAGLEV_ZONE_NAME: rt::Const<[i8; 28]> = rt::Const::new(rt::chars(b"maglev-compilation-job-zone"));

/// The function's name isn't free, and only traces and GDB show it.
pub unsafe fn flags_might_use_function_name() -> bool {
    flags_might_enable_maglev_tracing() || V8_FLAGS.trace_maglev.to_value()
}

pub unsafe fn specialize_to_function_context(
    isolate: Ptr<Isolate>,
    osr_offset: BytecodeOffset,
    function: DirectHandle<JSFunction>,
    specialize_to_function_context_override: optional_2<bool>,
) -> bool {
    if osr_offset.ne(BytecodeOffset::none()) {
        return false;
    }
    if !V8_FLAGS.maglev_function_context_specialization.to_value() {
        return false;
    }
    if specialize_to_function_context_override.has_value() {
        return *specialize_to_function_context_override.value_mut();
    }
    if function.shared().function_context_independent_compiled() {
        return false;
    }
    function.raw_feedback_cell().map().base.base.eq(ReadOnlyRoots::from_isolate(isolate)
        .one_closure_cell_map()
        .base
        .base
        .base)
}

impl MaglevCompilationInfo {
    pub unsafe fn construct(
        &self,
        isolate: Ptr<Isolate>,
        function: Handle_2<JSFunction>,
        osr_offset: BytecodeOffset,
        js_broker: optional_2<Ptr<JSHeapBroker>>,
        specialize_to_function_context: optional_2<bool>,
        is_turbolev: bool,
        function_name: Ptr<OptionalStringBasicString>,
        shared: MaybeHandle<SharedFunctionInfo>,
        bytecode: MaybeHandle<BytecodeArray>,
    ) {
        self.zone.construct_with_in_place_t::<28>(IN_PLACE, isolate.allocator(), MAGLEV_ZONE_NAME.p());
        self.m().zone_ptr = self.zone.deref_mut_2();
        self.m().broker = js_broker.value_or_ptrrtcvoid(Ptr::to(&mut Ptr::null()));
        self.m().toplevel_compilation_unit = Ptr::null();
        self.m().toplevel_function = function;
        self.m().pinned_shared = Handle_2::<SharedFunctionInfo>::new();
        self.m().pinned_bytecode = Handle_2::<BytecodeArray>::new();
        self.m().pinned_feedback_cell = Handle_2::<FeedbackCell>::new();
        self.m().pinned_native_context = Handle_2::<NativeContext>::new();
        self.m().function_name = string::new();
        self.m().code = Handle_2::<Code>::new();
        self.m().osr_offset = osr_offset;
        self.m().trace_id = (self.p().raw() as usize
            ^ function.base.address()
            ^ (if shared.is_null() { function.shared() } else { shared.to_handle_checked().deref() })
                .function_literal_id(RELAXED_LOAD) as usize) as u16;
        self.m().optimization_id = -1;
        self.m().owns_broker = !js_broker.has_value();
        self.m().is_turbolev = is_turbolev;
        self.m().could_not_inline_all_candidates = false;
        self.m().is_tracing_enabled = false;
        self.m().trace_json_enabled = false;
        self.m().graph_labeller = unique_ptr::<MaglevGraphLabeller, default_delete<MaglevGraphLabeller>>::new();
        self.m().code_generator = unique_ptr::<MaglevCodeGenerator, default_delete<MaglevCodeGenerator>>::new();
        self.m().flags = if is_turbolev { CompilationFlags::for_turbolev() } else { CompilationFlags::for_maglev() };
        self.m().specialize_to_function_context = self::specialize_to_function_context(
            isolate,
            osr_offset,
            DirectHandle::from_handle(function),
            specialize_to_function_context,
        );
        self.m().ph = unique_ptr::<PersistentHandles, default_delete<PersistentHandles>>::new();
        self.m().canonical_handles = unique_ptr::<CanonicalHandlesMap, default_delete<CanonicalHandlesMap>>::new();
        rt::dcheck!(self.owns_broker == shared.base.is_null());
        rt::dcheck!(self.owns_broker == bytecode.base.is_null());
        let sfi: Tagged<SharedFunctionInfo> =
            if shared.is_null() { function.shared() } else { shared.to_handle_checked().deref() };
        if __optional_storage_base::<string, __optional_destruct_base<string>>::has_value(&function_name.base) {
            self.function_name.assign_move((*function_name).deref_mut());
        } else if flags_might_use_function_name() {
            self.function_name.assign_str_2(rt::scoped(sfi.debug_name_c_str()).0.get());
        }
        if self.owns_broker {
            // Pin what the compilation starts from. This is all that has to happen on
            // the main thread, see initialize_broker for the rest.
            self.ph.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(isolate.new_persistent_handles()).0));
            self.m().toplevel_function = self.ph.new_handle(function.deref());
            self.m().pinned_shared = self.ph.new_handle(sfi);
            self.m().pinned_bytecode = self.ph.new_handle(sfi.get_bytecode_array_isolate(isolate));
            self.m().pinned_feedback_cell = self.ph.new_handle(function.raw_feedback_cell());
            self.m().pinned_native_context = self.ph.new_handle(function.native_context());
            // The broker looks the roots up in a map that belongs to the isolate.
            // Background threads would race to create it.
            rt::local!(ensure_root_index_map_exists = RootIndexMap::construct(isolate));
            // The broker must not take the objects above for uninitialized ones.
            isolate.heap_mut().publish_main_thread_pending_allocations();
        } else {
            // When borrowing an external broker off-thread (TurbolevFrontendPipeline),
            // use the SharedFunctionInfo and BytecodeArray handles pinned on the main
            // thread rather than re-reading them concurrently from the JSFunction.
            self.m().toplevel_compilation_unit = MaglevCompilationUnit::make_js_function(
                self.zone(),
                self.p(),
                DirectHandle::from_handle(function),
                shared.to_handle_checked(),
                bytecode.to_handle_checked(),
            );
        }
        if flags_might_enable_maglev_tracing() {
            self.m().is_tracing_enabled = sfi.passes_filter(
                (if is_turbolev { V8_FLAGS.p().trace_turbo_filter.p() } else { V8_FLAGS.p().maglev_print_filter.p() })
                    .to_value(),
            );
        }
        if (if is_turbolev { V8_FLAGS.p().trace_turbo.p() } else { V8_FLAGS.p().trace_maglev.p() }).to_value() {
            self.m().trace_json_enabled = sfi.passes_filter(
                (if is_turbolev { V8_FLAGS.p().trace_turbo_filter.p() } else { V8_FLAGS.p().maglev_print_filter.p() })
                    .to_value(),
            );
        }
        self.m().collect_source_positions = isolate.needs_detailed_optimized_code_line_info();
    }

    pub unsafe fn make(
        isolate: Ptr<Isolate>,
        function: Handle_2<JSFunction>,
        osr_offset: BytecodeOffset,
    ) -> unique_ptr<Self, default_delete<Self>> {
        let mut info = Self::new_without_broker(isolate, function, osr_offset);
        let _info = rt::guard(info.p());
        info.create_broker(isolate);
        rt::object!(persistent_scope = PersistentHandlesScope::construct(isolate));
        info.initialize_broker();
        // What the broker holds now takes the place of the pinned objects.
        Ptr::to(&mut rt::scoped(info.detach_persistent_handles()).0);
        info.set_persistent_handles(Ptr::to(&mut rt::scoped(persistent_scope.detach()).0));
        core::mem::forget(_info);
        info
    }

    /// Creating the broker takes longer than all else that the start of a job has
    /// to do, so concurrent jobs leave it to the background thread. The handles of
    /// initialize_broker need a persistent handles scope, or a local isolate that
    /// was attached to the broker between these two calls.
    pub unsafe fn create_broker(&self, isolate: Ptr<Isolate>) {
        rt::dcheck!(self.owns_broker);
        rt::dcheck!(self.broker.is_null());
        let p = rt::operator_new(size_of::<JSHeapBroker>()).cast::<JSHeapBroker>();
        p.construct_with_tracing_enabled(isolate, self.zone(), V8_FLAGS.trace_heap_broker.to_value(), CodeKind::MAGLEV);
        self.m().broker = p;
        self.canonical_handles.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(make_unique::<_, unique_ptr<CanonicalHandlesMap, default_delete<CanonicalHandlesMap>>>(
                CanonicalHandlesMap::new(isolate.heap_mut(), ZoneAllocationPolicy::with_zone(self.zone())),
            ))
            .0,
        ));
        self.zone().make_compilation_dependencies(self.broker(), self.zone());
        // The deps register themselves in the heap broker.
        self.broker().attach_compilation_info_maglev_compilation_info(self.p());
    }

    pub unsafe fn initialize_broker(&self) {
        rt::dcheck!(self.owns_broker);
        rt::dcheck!(self.toplevel_compilation_unit.is_null());
        rt::dcheck!(
            !self.broker().local_isolate().is_null() || PersistentHandlesScope::is_active(self.broker().isolate())
        );
        self.broker().initialize_and_start_serializing(DirectHandle::from_handle(self.pinned_native_context));
        self.broker().stop_serializing();
        self.m().toplevel_function = self
            .broker()
            .canonical_persistent_handle::<JSFunction, _, Handle_2<JSFunction>>(self.toplevel_function.deref());
        self.m().toplevel_compilation_unit = MaglevCompilationUnit::make(
            self.zone(),
            self.p(),
            make_ref::<SharedFunctionInfo, _, _>(self.broker(), self.pinned_shared.deref()),
            make_ref::<FeedbackCell, _, _>(self.broker(), self.pinned_feedback_cell.deref()),
            make_ref::<BytecodeArray, _, _>(self.broker(), self.pinned_bytecode.deref()),
        );
    }

    pub unsafe fn destroy(&self) {
        if self.owns_broker {
            if !self.broker.is_null() {
                self.broker.destroy();
                rt::operator_delete(self.broker.cast::<rt::c_void>());
            }
        }
        self.canonical_handles.destroy::<(), (), (), ()>();
        self.ph.destroy::<(), (), (), ()>();
        self.code_generator.destroy::<(), (), (), ()>();
        self.graph_labeller.destroy::<(), (), (), ()>();
        self.function_name.destroy();
        self.zone.destroy();
    }

    pub unsafe fn release_broker_and_zone(&self) {
        // DCHECK_NULL(canonical_handles);
        self.graph_labeller.reset::<(), (), (), ()>(Ptr::null());
        self.code_generator.reset::<(), (), (), ()>(Ptr::null());
        self.m().toplevel_compilation_unit = Ptr::null();
        if self.owns_broker {
            if !self.broker.is_null() {
                self.broker.destroy();
                rt::operator_delete(self.broker.cast::<rt::c_void>());
            }
            self.m().owns_broker = false;
        }
        self.m().broker = Ptr::null();
        // Reset zone last; zone() and broker() return nullptr afterwards, and
        // failed-job disposal on the main thread must not dereference them.
        self.m().zone_ptr = Ptr::null();
        __optional_destruct_base::<Zone>::reset_zone(&self.zone.base);
    }

    pub unsafe fn set_graph_labeller(&self, graph_labeller: Ptr<MaglevGraphLabeller>) {
        self.graph_labeller.reset::<(), (), (), ()>(graph_labeller);
    }

    pub unsafe fn set_code_generator(
        &self,
        mut code_generator: unique_ptr<MaglevCodeGenerator, default_delete<MaglevCodeGenerator>>,
    ) {
        let _code_generator = rt::guard(code_generator.p());
        self.code_generator.assign_move::<(), (), ()>(code_generator.p());
    }

    /// Persistent and canonical handles are passed back and forth between the
    /// Isolate, this info, and the LocalIsolate.
    pub unsafe fn set_persistent_handles(
        &self,
        persistent_handles: Ptr<unique_ptr<PersistentHandles, default_delete<PersistentHandles>>>,
    ) {
        // DCHECK_NULL(ph);
        self.ph.assign_move::<(), (), ()>(persistent_handles);
        // DCHECK_NOT_NULL(ph);
    }

    // DCHECK_NOT_NULL(ph);
    pub unsafe fn detach_persistent_handles(&self) -> unique_ptr<PersistentHandles, default_delete<PersistentHandles>> {
        unique_ptr::new_move(self.ph.p())
    }

    pub unsafe fn set_canonical_handles(
        &self,
        canonical_handles: Ptr<unique_ptr<CanonicalHandlesMap, default_delete<CanonicalHandlesMap>>>,
    ) {
        // DCHECK_NULL(canonical_handles);
        self.canonical_handles.assign_move::<(), (), ()>(canonical_handles);
        // DCHECK_NOT_NULL(canonical_handles);
    }

    pub unsafe fn is_detached(&self) -> bool { self.toplevel_function.native_context().is_detached() }

    pub unsafe fn detach_canonical_handles(
        &self,
    ) -> unique_ptr<CanonicalHandlesMap, default_delete<CanonicalHandlesMap>> {
        unique_ptr::new_move(self.canonical_handles.p())
    }
}
