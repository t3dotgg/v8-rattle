// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-compilation-info.cc, src/maglev/maglev-compilation-info.h

use crate::include::v8_internal::is64;
use crate::include::v8_maybe::Destroy;
use crate::lib::memory::{allocator, default_delete, make_unique, unique_ptr};
use crate::lib::optional::{
    NULLOPT, OptionalStringBasicString, OptionalZone, __optional_destruct_base, __optional_storage_base, optional,
};
use crate::lib::string::string;
use crate::lib::utility::IN_PLACE;
use crate::src::common::globals::RELAXED_LOAD;
use crate::src::compiler::heap_refs::SharedFunctionInfoRef;
use crate::src::compiler::js_heap_broker::{CanonicalHandles, DetachCanonicalHandles, JSHeapBroker};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles::{DirectHandle, Handle, direct_handle_tagged};
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::handles::persistent_handles::{PersistentHandles, PersistentHandlesScope};
use crate::src::heap::heap::Heap;
use crate::src::maglev::maglev_code_generator::MaglevCodeGenerator;
use crate::src::maglev::maglev_compilation_unit::MaglevCompilationUnit;
use crate::src::maglev::maglev_graph_labeller::MaglevGraphLabeller;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::contexts::NativeContext;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::utils::identity_map::CanonicalHandlesMap;
use crate::src::utils::utils::BytecodeOffset;
use crate::src::zone::zone::{Zone, ZoneAllocationPolicy};

#[inline]
pub unsafe fn flags_might_enable_maglev_tracing() -> bool {
    FlagValues::CODE_COMMENTS.to_bool()
        || V8_FLAGS.print_maglev_code.to_bool()
        || V8_FLAGS.print_maglev_graph.to_bool()
        || V8_FLAGS.print_maglev_graphs.to_bool()
        || V8_FLAGS.trace_maglev_escape_analysis.to_bool()
        || V8_FLAGS.trace_maglev_graph_building.to_bool()
        || V8_FLAGS.trace_maglev_inlining.to_bool()
        || V8_FLAGS.trace_turbo_inlining.to_bool()
        || V8_FLAGS.trace_maglev_phi_untagging.to_bool()
        || V8_FLAGS.trace_maglev_regalloc.to_bool()
        || V8_FLAGS.trace_maglev_truncation.to_bool()
        || V8_FLAGS.trace_maglev_kna.to_bool()
        || V8_FLAGS.trace_maglev_graph_optimizer.to_bool()
        || V8_FLAGS.trace_maglev_kna_processor.to_bool()
        || V8_FLAGS.turbolev_trace_loop_peeling.to_bool()
        || V8_FLAGS.trace_turbolev_escape_analysis.to_bool()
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
    pub min_inlining_frequency: f64,
}

impl CompilationFlags {
    #[inline]
    pub unsafe fn for_maglev() -> Self {
        // can_speculative_additive_safe_int
        // trace_loop_peeling
        // trace_escape_analysis
        // enable_truncated_int32_phis
        Self {
            can_speculative_additive_safe_int: false,
            trace_inlining: V8_FLAGS.trace_maglev_inlining.to_bool(),
            trace_loop_peeling: false,
            trace_escape_analysis: false,
            is_non_eager_inlining_enabled: V8_FLAGS.maglev_non_eager_inlining.to_bool(),
            is_inline_api_calls_enabled: V8_FLAGS.maglev_inline_api_calls.to_bool(),
            enable_truncated_int32_phis: false,
            max_eager_inlined_bytecode: V8_FLAGS.max_maglev_eager_inlined_bytecode_size.to_i32(),
            max_inlined_bytecode_size: V8_FLAGS.max_maglev_inlined_bytecode_size.to_i32(),
            max_inlined_bytecode_size_small: V8_FLAGS.max_maglev_inlined_bytecode_size_small.to_i32(),
            max_inlined_bytecode_size_small_with_heapnum_in_out: V8_FLAGS
                .max_maglev_inlined_bytecode_size_small_with_heapnum_in_out
                .to_i32(),
            max_inlined_bytecode_size_cumulative: V8_FLAGS.max_maglev_inlined_bytecode_size_cumulative.to_i32(),
            max_inlined_bytecode_size_small_total: V8_FLAGS.max_maglev_inlined_bytecode_size_small_total.to_i32(),
            max_inline_depth: V8_FLAGS.max_maglev_inline_depth.to_i32(),
            max_inline_depth_small: V8_FLAGS.max_maglev_hard_inline_depth.to_i32(),
            min_inlining_frequency: V8_FLAGS.min_maglev_inlining_frequency.to_f64(),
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
                && V8_FLAGS.turbolev_additive_safe_int_feedback.to_bool()
                && V8_FLAGS.turbolev_non_eager_inlining.to_bool(),
            trace_inlining: V8_FLAGS.trace_turbo_inlining.to_bool(),
            trace_loop_peeling: V8_FLAGS.turbolev_trace_loop_peeling.to_bool(),
            trace_escape_analysis: V8_FLAGS.trace_turbolev_escape_analysis.to_bool(),
            is_non_eager_inlining_enabled: V8_FLAGS.turbolev_non_eager_inlining.to_bool(),
            is_inline_api_calls_enabled: false,
            enable_truncated_int32_phis: V8_FLAGS.turbolev_truncated_int32_phis.to_bool(),
            max_eager_inlined_bytecode: V8_FLAGS.max_turbolev_eager_inlined_bytecode_size.to_i32(),
            max_inlined_bytecode_size: V8_FLAGS.max_inlined_bytecode_size.to_i32(),
            max_inlined_bytecode_size_small: V8_FLAGS.max_inlined_bytecode_size_small.to_i32(),
            max_inlined_bytecode_size_small_with_heapnum_in_out: V8_FLAGS
                .max_inlined_bytecode_size_small_with_heapnum_in_out
                .to_i32(),
            max_inlined_bytecode_size_cumulative: V8_FLAGS.max_inlined_bytecode_size_cumulative.to_i32(),
            max_inlined_bytecode_size_small_total: V8_FLAGS.max_inlined_bytecode_size_small_total.to_i32(),
            max_inline_depth: V8_FLAGS.max_turbolev_inline_depth.to_i32(),
            max_inline_depth_small: V8_FLAGS.max_turbolev_inline_depth.to_i32(),
            min_inlining_frequency: V8_FLAGS.min_inlining_frequency.to_f64(),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevCompilationInfo {
    pub zone: OptionalZone,
    pub zone_ptr: *mut Zone,
    pub broker: *mut JSHeapBroker,
    /// Must be initialized late since it requires an initialized heap broker.
    pub toplevel_compilation_unit: *mut MaglevCompilationUnit,
    pub toplevel_function: Handle<JSFunction>,
    pub function_name: string,
    pub code: Handle<Code>,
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
    /// 1) PersistentHandles created via PersistentHandlesScope inside of
    ///    CompilationHandleScope.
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
    /// Canonical handles follow the same path as described by the persistent
    /// handles above. The only difference is that is created in the
    /// CanonicalHandleScope(i.e step 1) is different).
    pub canonical_handles: unique_ptr<CanonicalHandlesMap, default_delete<CanonicalHandlesMap>>,
}

impl MaglevCompilationInfo {
    #[inline]
    pub unsafe fn new_for_turbolev(
        isolate: *mut Isolate,
        broker: *mut JSHeapBroker,
        function: Handle<JSFunction>,
        shared: Handle<SharedFunctionInfo>,
        bytecode: Handle<BytecodeArray>,
        osr_offset: BytecodeOffset,
        specialize_to_function_context: bool,
        function_name: *mut string,
    ) -> unique_ptr<Self, default_delete<Self>> {
        // Doesn't use make_unique due to the private ctor.
        rt::temp!(t, OptionalStringBasicString);
        let p = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::construct(
            p,
            isolate,
            function,
            osr_offset,
            optional::<*mut JSHeapBroker>::from_v_ref(broker),
            optional::<bool>::from_v_ref(specialize_to_function_context),
            /* is_turbolev= */ true,
            {
                *t.p() = OptionalStringBasicString::from_v(function_name);
                t.live()
            },
            MaybeHandle::<SharedFunctionInfo>::from_handle::<SharedFunctionInfo>(shared),
            MaybeHandle::<BytecodeArray>::from_handle::<BytecodeArray>(bytecode),
        );
        unique_ptr::with_p(p)
    }

    #[inline]
    pub unsafe fn make(
        isolate: *mut Isolate,
        function: Handle<JSFunction>,
        osr_offset: BytecodeOffset,
    ) -> unique_ptr<Self, default_delete<Self>> {
        // Doesn't use make_unique due to the private ctor.
        rt::temp!(t, OptionalStringBasicString);
        let p = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::construct(
            p,
            isolate,
            function,
            osr_offset,
            optional::<*mut JSHeapBroker>::from_nullopt_t_nullopt_t(NULLOPT),
            optional::<bool>::from_nullopt_t_bool(NULLOPT),
            false,
            {
                *t.p() = OptionalStringBasicString::from_nullopt_t(NULLOPT);
                t.live()
            },
            MaybeHandle::<SharedFunctionInfo>::new(),
            MaybeHandle::<BytecodeArray>::new(),
        );
        unique_ptr::with_p(p)
    }

    #[inline]
    pub unsafe fn zone(this: *mut Self) -> *mut Zone { (*this).zone_ptr }

    #[inline]
    pub unsafe fn broker(this: *const Self) -> *mut JSHeapBroker { (*this).broker }

    #[inline]
    pub unsafe fn toplevel_compilation_unit(this: *const Self) -> *mut MaglevCompilationUnit {
        (*this).toplevel_compilation_unit
    }

    #[inline]
    pub unsafe fn toplevel_function(this: *const Self) -> Handle<JSFunction> { (*this).toplevel_function }

    #[inline]
    pub unsafe fn function_name(this: *const Self) -> *const string { &raw const (*this).function_name }

    #[inline]
    pub unsafe fn toplevel_osr_offset(this: *const Self) -> BytecodeOffset { (*this).osr_offset }

    #[inline]
    pub unsafe fn toplevel_is_osr(this: *const Self) -> bool { (*this).osr_offset.ne(BytecodeOffset::none()) }

    #[inline]
    pub unsafe fn set_code(this: *mut Self, code: Handle<Code>) { (*this).code = code; }

    #[inline]
    pub unsafe fn get_code(this: *mut Self) -> MaybeHandle<Code> {
        MaybeHandle::<Code>::from_handle::<Code>((*this).code)
    }

    #[inline]
    pub unsafe fn is_turbolev(this: *const Self) -> bool { (*this).is_turbolev }

    #[inline]
    pub unsafe fn is_tracing_enabled(this: *const Self) -> bool { (*this).is_tracing_enabled }

    #[inline]
    pub unsafe fn trace_json_enabled(this: *const Self) -> bool { (*this).trace_json_enabled }

    #[inline]
    pub unsafe fn has_graph_labeller(this: *const Self) -> bool { (*this).graph_labeller.to_bool() }

    #[inline]
    pub unsafe fn graph_labeller(this: *const Self) -> *mut MaglevGraphLabeller { (*this).graph_labeller.get() }

    #[inline]
    pub unsafe fn code_generator(this: *const Self) -> *mut MaglevCodeGenerator { (*this).code_generator.get() }

    #[inline]
    pub unsafe fn collect_source_positions(this: *const Self) -> bool { (*this).collect_source_positions }

    #[inline]
    pub unsafe fn specialize_to_function_context(this: *const Self) -> bool { (*this).specialize_to_function_context }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> *const CompilationFlags { &raw const (*this).flags }

    #[inline]
    pub unsafe fn trace_id(this: *const Self) -> u16 { (*this).trace_id }

    #[inline]
    pub unsafe fn optimization_id(this: *const Self) -> i32 { (*this).optimization_id }

    #[inline]
    pub unsafe fn set_optimization_id(this: *mut Self, id: i32) { (*this).optimization_id = id; }

    #[inline]
    pub unsafe fn could_not_inline_all_candidates(this: *mut Self) -> bool { (*this).could_not_inline_all_candidates }

    #[inline]
    pub unsafe fn set_could_not_inline_all_candidates(this: *mut Self) {
        (*this).could_not_inline_all_candidates = true;
    }

    /// Storing the raw pointer to the CanonicalHandlesMap is generally not safe.
    /// Use DetachCanonicalHandles() to transfer ownership instead.
    /// We explicitly allow the JSHeapBroker to store the raw pointer as it is
    /// guaranteed that the MaglevCompilationInfo's lifetime exceeds the lifetime
    /// of the broker.
    #[inline]
    pub unsafe fn canonical_handles(this: *mut Self) -> *mut CanonicalHandlesMap { (*this).canonical_handles.get() }
}

rt::forward!(MaglevCompilationInfo as CanonicalHandles: canonical_handles(this: *mut Self) -> *mut CanonicalHandlesMap = Self::canonical_handles);

pub static MAGLEV_ZONE_NAME: rt::Const<[i8; 28]> = rt::Const::new(rt::chars(b"maglev-compilation-job-zone"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevCompilationHandleScope {
    pub info: *mut MaglevCompilationInfo,
    pub persistent: PersistentHandlesScope,
}

impl MaglevCompilationHandleScope {
    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, info: *mut MaglevCompilationInfo) {
        (*this).info = info;
        PersistentHandlesScope::construct(&raw mut (*this).persistent, isolate);
        MaglevCompilationInfo::reopen_and_canonicalize_handles_in_new_scope(info, isolate);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MaglevCompilationInfo::set_persistent_handles(
            (*this).info,
            &mut rt::scoped(PersistentHandlesScope::detach(&raw mut (*this).persistent)).0,
        );
        PersistentHandlesScope::destroy(&raw mut (*this).persistent);
    }
}

impl rt::Destroy for MaglevCompilationHandleScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut MaglevCompilationHandleScope) { MaglevCompilationHandleScope::destroy(this) }
}

pub unsafe fn specialize_to_function_context(
    isolate: *mut Isolate,
    osr_offset: BytecodeOffset,
    function: DirectHandle<JSFunction>,
    mut specialize_to_function_context_override: optional<bool>,
) -> bool {
    if osr_offset.ne(BytecodeOffset::none()) {
        return false;
    }
    if !V8_FLAGS.maglev_function_context_specialization.to_bool() {
        return false;
    }
    if specialize_to_function_context_override.base.base.base.base.base.has_value() {
        return *optional::<bool>::value_mut(&raw mut specialize_to_function_context_override);
    }
    if SharedFunctionInfo::function_context_independent_compiled(
        JSFunction::shared(function.arrow().arrow().arrow()).arrow(),
    ) {
        return false;
    }
    HeapObject::map(JSFunction::raw_feedback_cell(function.arrow().arrow().arrow()).arrow() as *const HeapObject)
        .base
        .base
        .eq(ReadOnlyRoots::from_isolate(isolate).one_closure_cell_map().base.base.base)
}

impl MaglevCompilationInfo {
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        function: Handle<JSFunction>,
        osr_offset: BytecodeOffset,
        mut js_broker: optional<*mut JSHeapBroker>,
        specialize_to_function_context: optional<bool>,
        is_turbolev: bool,
        function_name: *mut OptionalStringBasicString,
        shared: MaybeHandle<SharedFunctionInfo>,
        bytecode: MaybeHandle<BytecodeArray>,
    ) {
        OptionalZone::construct_with_in_place_t::<28>(
            &raw mut (*this).zone,
            IN_PLACE,
            Isolate::allocator(isolate),
            MAGLEV_ZONE_NAME.p(),
        );
        (*this).zone_ptr = OptionalZone::deref_mut_2(&raw mut (*this).zone);
        (*this).broker = if js_broker.base.base.base.base.base.has_value() {
            *optional::<*mut JSHeapBroker>::value_mut(&raw mut js_broker)
        } else {
            let p = rt::operator_new(size_of::<JSHeapBroker>()) as *mut JSHeapBroker;
            JSHeapBroker::construct_with_tracing_enabled(
                p,
                isolate,
                Self::zone(this),
                V8_FLAGS.trace_heap_broker.to_bool(),
                CodeKind::MAGLEV,
            );
            p
        };
        (*this).toplevel_compilation_unit = std::ptr::null_mut::<MaglevCompilationUnit>();
        (*this).toplevel_function = function;
        (*this).function_name = {
            if __optional_storage_base::<string, __optional_destruct_base<string>>::has_value(
                &raw const (*function_name).base.base.base.base.base,
            ) {
                string::new_move(OptionalStringBasicString::deref_mut(function_name))
            } else {
                string::with_s(
                    rt::scoped(SharedFunctionInfo::debug_name_c_str(
                        JSFunction::shared(function.arrow().arrow()).arrow(),
                    ))
                    .0
                    .get(),
                    rt::zeroed!(allocator<i8>),
                )
            }
        };
        (*this).code = Handle::<Code>::new();
        (*this).osr_offset = osr_offset;
        (*this).trace_id = (this as usize
            ^ function.base.address()
            ^ SharedFunctionInfo::function_literal_id(
                (if shared.base.is_null() {
                    JSFunction::shared(function.arrow().arrow())
                } else {
                    shared.to_handle_checked().deref()
                })
                .arrow(),
                RELAXED_LOAD,
            ) as usize) as u16;
        (*this).optimization_id = -1;
        (*this).owns_broker = !js_broker.base.base.base.base.base.has_value();
        (*this).is_turbolev = is_turbolev;
        (*this).could_not_inline_all_candidates = false;
        (*this).is_tracing_enabled = false;
        (*this).trace_json_enabled = false;
        (*this).graph_labeller = unique_ptr::<MaglevGraphLabeller, default_delete<MaglevGraphLabeller>>::new();
        (*this).code_generator = unique_ptr::<MaglevCodeGenerator, default_delete<MaglevCodeGenerator>>::new();
        (*this).flags = if is_turbolev { CompilationFlags::for_turbolev() } else { CompilationFlags::for_maglev() };
        (*this).specialize_to_function_context = self::specialize_to_function_context(
            isolate,
            osr_offset,
            DirectHandle::<JSFunction>::from_handle(function),
            specialize_to_function_context,
        );
        (*this).ph = unique_ptr::<PersistentHandles, default_delete<PersistentHandles>>::new();
        (*this).canonical_handles = unique_ptr::<CanonicalHandlesMap, default_delete<CanonicalHandlesMap>>::new();
        if (*this).owns_broker {
            unique_ptr::<CanonicalHandlesMap, default_delete<CanonicalHandlesMap>>::assign_move::<(), (), ()>(
                &raw mut (*this).canonical_handles,
                &mut rt::scoped(make_unique::<
                    CanonicalHandlesMap,
                    unique_ptr<CanonicalHandlesMap, default_delete<CanonicalHandlesMap>>,
                >(CanonicalHandlesMap::new(
                    Isolate::heap_mut(isolate),
                    ZoneAllocationPolicy::with_zone(Self::zone(this)),
                )))
                .0,
            );
            rt::object!(compilation = MaglevCompilationHandleScope::construct(isolate, this));
            Zone::make_compilation_dependencies(Self::zone(this), Self::broker(this), Self::zone(this));
            // The deps register themselves in the heap broker.
            JSHeapBroker::attach_compilation_info::<Self>(Self::broker(this), this);
            // Heap broker initialization may already use is_pending_allocation.
            Heap::publish_main_thread_pending_allocations(Isolate::heap_mut(isolate));
            JSHeapBroker::initialize_and_start_serializing(
                Self::broker(this),
                direct_handle_tagged::<Tagged<NativeContext>, NativeContext>(
                    JSFunction::native_context(function.arrow().arrow()),
                    isolate,
                ),
            );
            JSHeapBroker::stop_serializing(Self::broker(this));
            // Serialization may have allocated.
            Heap::publish_main_thread_pending_allocations(Isolate::heap_mut(isolate));
            (*this).toplevel_compilation_unit = MaglevCompilationUnit::make(Self::zone(this), this, function);
        } else {
            // When borrowing an external broker off-thread (TurbolevFrontendPipeline),
            // use the SharedFunctionInfo and BytecodeArray handles pinned on the main
            // thread rather than re-reading them concurrently from the JSFunction.
            (*this).toplevel_compilation_unit = MaglevCompilationUnit::make_direct_handle(
                Self::zone(this),
                this,
                DirectHandle::<JSFunction>::from_handle(function),
                shared.to_handle_checked(),
                bytecode.to_handle_checked(),
            );
        }
        if flags_might_enable_maglev_tracing() {
            (*this).is_tracing_enabled = SharedFunctionInfo::passes_filter(
                SharedFunctionInfoRef::object(&MaglevCompilationUnit::shared_function_info(
                    (*this).toplevel_compilation_unit,
                ))
                .arrow()
                .arrow(),
                (*if is_turbolev {
                    &raw mut (*V8_FLAGS.p()).trace_turbo_filter
                } else {
                    &raw mut (*V8_FLAGS.p()).maglev_print_filter
                })
                .to_str(),
            );
        }
        if (*if is_turbolev { &raw mut (*V8_FLAGS.p()).trace_turbo } else { &raw mut (*V8_FLAGS.p()).trace_maglev })
            .to_bool()
        {
            (*this).trace_json_enabled = SharedFunctionInfo::passes_filter(
                SharedFunctionInfoRef::object(&MaglevCompilationUnit::shared_function_info(
                    (*this).toplevel_compilation_unit,
                ))
                .arrow()
                .arrow(),
                (*if is_turbolev {
                    &raw mut (*V8_FLAGS.p()).trace_turbo_filter
                } else {
                    &raw mut (*V8_FLAGS.p()).maglev_print_filter
                })
                .to_str(),
            );
        }
        (*this).collect_source_positions = Isolate::needs_detailed_optimized_code_line_info(isolate);
    }

    pub unsafe fn destroy(this: *mut Self) {
        if (*this).owns_broker {
            if !(*this).broker.is_null() {
                JSHeapBroker::destroy((*this).broker);
                rt::operator_delete((*this).broker as *mut rt::c_void);
            }
        }
        unique_ptr::<CanonicalHandlesMap, default_delete<CanonicalHandlesMap>>::destroy::<(), (), ()>(
            &raw mut (*this).canonical_handles,
        );
        unique_ptr::<PersistentHandles, default_delete<PersistentHandles>>::destroy_2::<()>(&raw mut (*this).ph);
        unique_ptr::<MaglevCodeGenerator, default_delete<MaglevCodeGenerator>>::destroy_2::<()>(
            &raw mut (*this).code_generator,
        );
        unique_ptr::<MaglevGraphLabeller, default_delete<MaglevGraphLabeller>>::destroy_2::<()>(
            &raw mut (*this).graph_labeller,
        );
        string::destroy(&raw mut (*this).function_name);
        OptionalZone::destroy(&raw mut (*this).zone);
    }
}

rt::forward!(MaglevCompilationInfo as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl MaglevCompilationInfo {
    pub unsafe fn release_broker_and_zone(this: *mut Self) {
        unique_ptr::<MaglevGraphLabeller, default_delete<MaglevGraphLabeller>>::reset::<()>(
            &raw mut (*this).graph_labeller,
            std::ptr::null_mut::<MaglevGraphLabeller>(),
        );
        unique_ptr::<MaglevCodeGenerator, default_delete<MaglevCodeGenerator>>::reset::<()>(
            &raw mut (*this).code_generator,
            std::ptr::null_mut::<MaglevCodeGenerator>(),
        );
        (*this).toplevel_compilation_unit = std::ptr::null_mut::<MaglevCompilationUnit>();
        if (*this).owns_broker {
            if !(*this).broker.is_null() {
                JSHeapBroker::destroy((*this).broker);
                rt::operator_delete((*this).broker as *mut rt::c_void);
            }
            (*this).owns_broker = false;
        }
        (*this).broker = std::ptr::null_mut::<JSHeapBroker>();
        // Reset zone last; zone() and broker() return nullptr afterwards, and
        // failed-job disposal on the main thread must not dereference them.
        (*this).zone_ptr = std::ptr::null_mut::<Zone>();
        __optional_destruct_base::<Zone>::reset(&raw mut (*this).zone.base.base.base.base.base.base);
    }

    pub unsafe fn set_graph_labeller(this: *mut Self, graph_labeller: *mut MaglevGraphLabeller) {
        unique_ptr::<MaglevGraphLabeller, default_delete<MaglevGraphLabeller>>::reset::<()>(
            &raw mut (*this).graph_labeller,
            graph_labeller,
        );
    }

    pub unsafe fn set_code_generator(
        this: *mut Self,
        mut code_generator: unique_ptr<MaglevCodeGenerator, default_delete<MaglevCodeGenerator>>,
    ) {
        let _code_generator = rt::guard(&raw mut code_generator);
        unique_ptr::<MaglevCodeGenerator, default_delete<MaglevCodeGenerator>>::assign_move_unique_ptr(
            &raw mut (*this).code_generator,
            &raw mut code_generator,
        );
    }
}

pub unsafe fn canonical_handle(
    canonical_handles: *mut CanonicalHandlesMap,
    object: Tagged<JSFunction>,
    isolate: *mut Isolate,
) -> Handle<JSFunction> {
    let find_result =
        CanonicalHandlesMap::find_or_insert_tagged(canonical_handles, TaggedObject::from_tagged_impl(object.base.base));
    if !find_result.already_exists {
        *find_result.entry = Handle::<JSFunction>::with_object(object, isolate).base.location();
    }
    Handle::with_location(*find_result.entry)
}

impl MaglevCompilationInfo {
    /// Must be called from within a MaglevCompilationHandleScope. Transfers owned
    /// handles (e.g. shared, function) to the new scope.
    pub unsafe fn reopen_and_canonicalize_handles_in_new_scope(this: *mut Self, isolate: *mut Isolate) {
        (*this).toplevel_function =
            canonical_handle((*this).canonical_handles.get(), (*this).toplevel_function.deref(), isolate);
    }

    /// Persistent and canonical handles are passed back and forth between the
    /// Isolate, this info, and the LocalIsolate.
    pub unsafe fn set_persistent_handles(
        this: *mut Self,
        persistent_handles: *mut unique_ptr<PersistentHandles, default_delete<PersistentHandles>>,
    ) {
        unique_ptr::<PersistentHandles, default_delete<PersistentHandles>>::assign_move_unique_ptr(
            &raw mut (*this).ph,
            persistent_handles,
        );
    }

    pub unsafe fn detach_persistent_handles(
        this: *mut Self,
    ) -> unique_ptr<PersistentHandles, default_delete<PersistentHandles>> {
        unique_ptr::new_move(&raw mut (*this).ph)
    }

    pub unsafe fn set_canonical_handles(
        this: *mut Self,
        canonical_handles: *mut unique_ptr<CanonicalHandlesMap, default_delete<CanonicalHandlesMap>>,
    ) {
        unique_ptr::<CanonicalHandlesMap, default_delete<CanonicalHandlesMap>>::assign_move::<(), (), ()>(
            &raw mut (*this).canonical_handles,
            canonical_handles,
        );
    }

    pub unsafe fn is_detached(this: *mut Self) -> bool {
        NativeContext::is_detached(JSFunction::native_context((*this).toplevel_function.arrow().arrow()).arrow())
    }

    pub unsafe fn detach_canonical_handles(
        this: *mut Self,
    ) -> unique_ptr<CanonicalHandlesMap, default_delete<CanonicalHandlesMap>> {
        unique_ptr::new_move(&raw mut (*this).canonical_handles)
    }
}

rt::forward!(MaglevCompilationInfo as DetachCanonicalHandles: detach_canonical_handles(this: *mut Self) -> unique_ptr<CanonicalHandlesMap, default_delete<CanonicalHandlesMap>> = Self::detach_canonical_handles);
