// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-compilation-info.cc, src/maglev/maglev-compilation-info.h

use crate::include::v8_internal::Is64;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    make_unique_T_712, unique_ptr_CanonicalHandlesMap, unique_ptr_MaglevCodeGenerator,
    unique_ptr_MaglevCompilationInfo, unique_ptr_MaglevGraphLabeller, unique_ptr_PersistentHandles,
};
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::{
    __Cr___optional_destruct_base_85709, __Cr_optional_15d95, __Cr_optional_695cf, __optional_move_base_Zone_0,
    __optional_move_base_string_0, __optional_storage_base_string,
};
use crate::lib::__utility::in_place::in_place;
use crate::lib::string::string;
use crate::src::common::globals::kRelaxedLoad;
use crate::src::compiler::heap_refs::SharedFunctionInfoRef;
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValues, v8_flags};
use crate::src::handles::handles::{DirectHandle, Handle, internal_direct_handle_T_Isolate_ptr_140_6c2a3};
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::handles::persistent_handles::PersistentHandlesScope;
use crate::src::heap::heap::Heap;
use crate::src::maglev::maglev_code_generator::MaglevCodeGenerator;
use crate::src::maglev::maglev_compilation_unit::MaglevCompilationUnit;
use crate::src::maglev::maglev_graph_labeller::MaglevGraphLabeller;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::code_kind;
use crate::src::objects::contexts::NativeContext;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object, internal_Tagged_c3d49};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::utils::identity_map::internal_IdentityMap_77165;
use crate::src::utils::utils::BytecodeOffset;
use crate::src::zone::zone::{Zone, ZoneAllocationPolicy};

pub static kMaglevZoneName: rt::Const<[i8; 28]> = rt::Const::new(rt::chars(b"maglev-compilation-job-zone"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevCompilationHandleScope {
    pub info_: *mut MaglevCompilationInfo,
    pub persistent_: PersistentHandlesScope,
}

impl rt::Destroy for MaglevCompilationHandleScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut MaglevCompilationHandleScope) { MaglevCompilationHandleScope::dtor(this) }
}

impl MaglevCompilationHandleScope {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, info: *mut MaglevCompilationInfo) {
        (*this).info_ = info;
        PersistentHandlesScope::ctor(&raw mut (*this).persistent_, isolate);
        MaglevCompilationInfo::ReopenAndCanonicalizeHandlesInNewScope(info, isolate);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        MaglevCompilationInfo::set_persistent_handles(
            (*this).info_,
            &mut rt::scoped(PersistentHandlesScope::Detach(&raw mut (*this).persistent_)).0,
        );
        PersistentHandlesScope::dtor(&raw mut (*this).persistent_);
    }
}

pub unsafe fn SpecializeToFunctionContext(
    isolate: *mut Isolate,
    osr_offset: BytecodeOffset,
    function: DirectHandle<JSFunction>,
    mut specialize_to_function_context_override: __Cr_optional_15d95<bool>,
) -> bool {
    if osr_offset.op_ne(BytecodeOffset::None_()) {
        return false;
    }
    if !(*v8_flags.p()).maglev_function_context_specialization.to_bool() {
        return false;
    }
    if specialize_to_function_context_override.base.base.base.base.base.__Cr_has_value_const_bef97() {
        return *__Cr_optional_15d95::<bool>::__Cr_value_f7c19(&raw mut specialize_to_function_context_override);
    }
    if SharedFunctionInfo::function_context_independent_compiled(
        JSFunction::shared(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
    ) {
        return false;
    }
    HeapObject::map(
        JSFunction::raw_feedback_cell(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow()
            as *const HeapObject,
    )
    .base
    .base
    .op_eq::<1>(ReadOnlyRoots::new_Isolate_ptr(isolate).one_closure_cell_map().base.base.base)
}

impl MaglevCompilationInfo {
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        function: Handle<JSFunction>,
        osr_offset: BytecodeOffset,
        mut js_broker: __Cr_optional_15d95<*mut JSHeapBroker>,
        specialize_to_function_context: __Cr_optional_15d95<bool>,
        is_turbolev: bool,
        function_name: *mut __Cr_optional_695cf<string, __optional_move_base_string_0>,
        shared: MaybeHandle<SharedFunctionInfo>,
        bytecode: MaybeHandle<BytecodeArray>,
    ) {
        __Cr_optional_695cf::<Zone, __optional_move_base_Zone_0>::ctor_in_place_t::<28>(
            &raw mut (*this).zone_,
            in_place,
            Isolate::allocator(isolate),
            kMaglevZoneName.p(),
        );
        (*this).zone_ptr_ =
            __Cr_optional_695cf::<Zone, __optional_move_base_Zone_0>::__Cr_op_deref_3969b(&raw mut (*this).zone_);
        (*this).broker_ = if js_broker.base.base.base.base.base.__Cr_has_value_const_bef97() {
            *__Cr_optional_15d95::<*mut JSHeapBroker>::__Cr_value_f7c19(&raw mut js_broker)
        } else {
            let p_1 = rt::operator_new(size_of::<JSHeapBroker>()) as *mut JSHeapBroker;
            JSHeapBroker::ctor_bool(
                p_1,
                isolate,
                Self::zone(this),
                (*v8_flags.p()).trace_heap_broker.to_bool(),
                code_kind::MAGLEV,
            );
            p_1
        };
        (*this).toplevel_compilation_unit_ = std::ptr::null_mut::<MaglevCompilationUnit>();
        (*this).toplevel_function_ = function;
        if __optional_storage_base_string::__Cr_has_value_const_c7ad7(
            &raw const (*function_name).base.base.base.base.base,
        ) {
            string::__Cr_ctor_string_ref_c350e(
                &raw mut (*this).function_name_,
                __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_op_deref_6c06b(function_name),
            );
        } else {
            string::ctor_0(
                &raw mut (*this).function_name_,
                rt::scoped(SharedFunctionInfo::DebugNameCStr(
                    JSFunction::shared(function.internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
                ))
                .0
                .get(),
                rt::zeroed!(allocator<i8>),
            );
        }
        (*this).code_ = Handle::<Code>::new();
        (*this).osr_offset_ = osr_offset;
        (*this).trace_id_ = (this as usize
            ^ function.base.address()
            ^ SharedFunctionInfo::function_literal_id(
                (if shared.base.is_null() {
                    JSFunction::shared(function.internal_op_arrow_const_e867b().op_arrow())
                } else {
                    shared.ToHandleChecked().internal_op_deref_const_a21ff()
                })
                .op_arrow(),
                kRelaxedLoad,
            ) as usize) as u16;
        (*this).optimization_id_ = -1;
        (*this).owns_broker_ = !js_broker.base.base.base.base.base.__Cr_has_value_const_bef97();
        (*this).is_turbolev_ = is_turbolev;
        (*this).could_not_inline_all_candidates_ = false;
        (*this).is_tracing_enabled_ = false;
        (*this).trace_json_enabled_ = false;
        (*this).graph_labeller_ = unique_ptr_MaglevGraphLabeller::new_157();
        (*this).code_generator_ = unique_ptr_MaglevCodeGenerator::new_157();
        (*this).flags_ = if is_turbolev { CompilationFlags::ForTurbolev() } else { CompilationFlags::ForMaglev() };
        (*this).specialize_to_function_context_ = SpecializeToFunctionContext(
            isolate,
            osr_offset,
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(function),
            specialize_to_function_context,
        );
        (*this).ph_ = unique_ptr_PersistentHandles::new_157();
        (*this).canonical_handles_ = unique_ptr_CanonicalHandlesMap::new_157();
        if (*this).owns_broker_ {
            unique_ptr_CanonicalHandlesMap::op_assign_unique_ptr_CanonicalHandlesMap_ref(
                &raw mut (*this).canonical_handles_,
                &mut rt::scoped(make_unique_T_712::<internal_IdentityMap_77165<*mut usize>>(
                    internal_IdentityMap_77165::<*mut usize>::internal_new_Heap_ptr_ZoneAllocationPolicy_f0d16(
                        Isolate::heap(isolate),
                        ZoneAllocationPolicy::new_Zone_ptr(Self::zone(this)),
                    ),
                ))
                .0,
            );
            rt::local!(compilation, MaglevCompilationHandleScope);
            MaglevCompilationHandleScope::ctor(compilation, isolate, this);
            let _compilation = rt::guard(compilation);
            Zone::New_CompilationDependencies(Self::zone(this), Self::broker(this), Self::zone(this));
            // The deps register themselves in the heap broker.
            JSHeapBroker::AttachCompilationInfo_MaglevCompilationInfo(Self::broker(this), this);
            // Heap broker initialization may already use IsPendingAllocation.
            Heap::PublishMainThreadPendingAllocations(Isolate::heap(isolate));
            JSHeapBroker::InitializeAndStartSerializing(
                Self::broker(this),
                internal_direct_handle_T_Isolate_ptr_140_6c2a3::<NativeContext>(
                    JSFunction::native_context(function.internal_op_arrow_const_e867b().op_arrow()),
                    isolate,
                ),
            );
            JSHeapBroker::StopSerializing(Self::broker(this));
            // Serialization may have allocated.
            Heap::PublishMainThreadPendingAllocations(Isolate::heap(isolate));
            (*this).toplevel_compilation_unit_ = MaglevCompilationUnit::New(Self::zone(this), this, function);
        } else {
            // When borrowing an external broker off-thread (TurbolevFrontendPipeline),
            // use the SharedFunctionInfo and BytecodeArray handles pinned on the main
            // thread rather than re-reading them concurrently from the JSFunction.
            (*this).toplevel_compilation_unit_ = MaglevCompilationUnit::New_DirectHandle_JSFunction(
                Self::zone(this),
                this,
                DirectHandle::<JSFunction>::internal_new_T_674_f08ef(function),
                shared.ToHandleChecked(),
                bytecode.ToHandleChecked(),
            );
        }
        if FlagsMightEnableMaglevTracing() {
            (*this).is_tracing_enabled_ = SharedFunctionInfo::PassesFilter(
                SharedFunctionInfoRef::object(&MaglevCompilationUnit::shared_function_info(
                    (*this).toplevel_compilation_unit_,
                ))
                .internal_op_arrow_const_e867b()
                .op_arrow(),
                (*if is_turbolev {
                    &raw mut (*v8_flags.p()).trace_turbo_filter
                } else {
                    &raw mut (*v8_flags.p()).maglev_print_filter
                })
                .to_i8_ptr(),
            );
        }
        if (*if is_turbolev { &raw mut (*v8_flags.p()).trace_turbo } else { &raw mut (*v8_flags.p()).trace_maglev })
            .to_bool()
        {
            (*this).trace_json_enabled_ = SharedFunctionInfo::PassesFilter(
                SharedFunctionInfoRef::object(&MaglevCompilationUnit::shared_function_info(
                    (*this).toplevel_compilation_unit_,
                ))
                .internal_op_arrow_const_e867b()
                .op_arrow(),
                (*if is_turbolev {
                    &raw mut (*v8_flags.p()).trace_turbo_filter
                } else {
                    &raw mut (*v8_flags.p()).maglev_print_filter
                })
                .to_i8_ptr(),
            );
        }
        (*this).collect_source_positions_ = Isolate::NeedsDetailedOptimizedCodeLineInfo(isolate);
    }

    pub unsafe fn dtor(this: *mut Self) {
        if (*this).owns_broker_ {
            if !(*this).broker_.is_null() {
                JSHeapBroker::dtor((*this).broker_);
                rt::operator_delete((*this).broker_ as *mut rt::c_void);
            }
        }
        unique_ptr_CanonicalHandlesMap::__Cr_dtor_6edbe(&raw mut (*this).canonical_handles_);
        unique_ptr_PersistentHandles::__Cr_dtor_6d1e6(&raw mut (*this).ph_);
        unique_ptr_MaglevCodeGenerator::__Cr_dtor_b9191(&raw mut (*this).code_generator_);
        unique_ptr_MaglevGraphLabeller::__Cr_dtor_ff467(&raw mut (*this).graph_labeller_);
        string::__Cr_dtor_8796b(&raw mut (*this).function_name_);
        __Cr_optional_695cf::<Zone, __optional_move_base_Zone_0>::__Cr_dtor_7b62e(&raw mut (*this).zone_);
    }

    pub unsafe fn ReleaseBrokerAndZone(this: *mut Self) {
        unique_ptr_MaglevGraphLabeller::reset_MaglevGraphLabeller_ptr(
            &raw mut (*this).graph_labeller_,
            std::ptr::null_mut::<MaglevGraphLabeller>(),
        );
        unique_ptr_MaglevCodeGenerator::reset_MaglevCodeGenerator_ptr(
            &raw mut (*this).code_generator_,
            std::ptr::null_mut::<MaglevCodeGenerator>(),
        );
        (*this).toplevel_compilation_unit_ = std::ptr::null_mut::<MaglevCompilationUnit>();
        if (*this).owns_broker_ {
            if !(*this).broker_.is_null() {
                JSHeapBroker::dtor((*this).broker_);
                rt::operator_delete((*this).broker_ as *mut rt::c_void);
            }
            (*this).owns_broker_ = false;
        }
        (*this).broker_ = std::ptr::null_mut::<JSHeapBroker>();
        // Reset zone_ last; zone() and broker() return nullptr afterwards, and
        // failed-job disposal on the main thread must not dereference them.
        (*this).zone_ptr_ = std::ptr::null_mut::<Zone>();
        __Cr___optional_destruct_base_85709::<Zone>::__Cr_reset_5c9d2(
            &raw mut (*this).zone_.base.base.base.base.base.base,
        );
    }

    pub unsafe fn set_graph_labeller(this: *mut Self, graph_labeller: *mut MaglevGraphLabeller) {
        unique_ptr_MaglevGraphLabeller::reset_MaglevGraphLabeller_ptr(&raw mut (*this).graph_labeller_, graph_labeller);
    }

    pub unsafe fn set_code_generator(this: *mut Self, mut code_generator: unique_ptr_MaglevCodeGenerator) {
        let _code_generator = rt::guard(&raw mut code_generator);
        unique_ptr_MaglevCodeGenerator::op_assign_unique_ptr_MaglevCodeGenerator_ref(
            &raw mut (*this).code_generator_,
            &raw mut code_generator,
        );
    }
}

pub unsafe fn CanonicalHandle_JSFunction(
    canonical_handles: *mut internal_IdentityMap_77165<*mut usize>,
    object: internal_Tagged_c3d49<JSFunction, Tagged_HeapObject>,
    isolate: *mut Isolate,
) -> Handle<JSFunction> {
    let find_result = internal_IdentityMap_77165::<*mut usize>::FindOrInsert(
        canonical_handles,
        Tagged_Object::new_TaggedImpl_1_usize(object.base.base),
    );
    if !find_result.already_exists {
        *find_result.entry = Handle::<JSFunction>::internal_new_T_Isolate_ptr_8d6f3(object, isolate).base.location();
    }
    Handle::<JSFunction>::new_usize_ptr(*find_result.entry)
}

impl MaglevCompilationInfo {
    /// Must be called from within a MaglevCompilationHandleScope. Transfers owned
    /// handles (e.g. shared_, function_) to the new scope.
    pub unsafe fn ReopenAndCanonicalizeHandlesInNewScope(this: *mut Self, isolate: *mut Isolate) {
        (*this).toplevel_function_ = CanonicalHandle_JSFunction(
            (*this).canonical_handles_.get(),
            (*this).toplevel_function_.internal_op_deref_const_a21ff(),
            isolate,
        );
    }

    /// Persistent and canonical handles are passed back and forth between the
    /// Isolate, this info, and the LocalIsolate.
    pub unsafe fn set_persistent_handles(this: *mut Self, persistent_handles: *mut unique_ptr_PersistentHandles) {
        unique_ptr_PersistentHandles::op_assign_unique_ptr_PersistentHandles_ref(
            &raw mut (*this).ph_,
            persistent_handles,
        );
    }

    pub unsafe fn DetachPersistentHandles(this: *mut Self) -> unique_ptr_PersistentHandles {
        unique_ptr_PersistentHandles::new(&raw mut (*this).ph_)
    }

    pub unsafe fn set_canonical_handles(this: *mut Self, canonical_handles: *mut unique_ptr_CanonicalHandlesMap) {
        unique_ptr_CanonicalHandlesMap::op_assign_unique_ptr_CanonicalHandlesMap_ref(
            &raw mut (*this).canonical_handles_,
            canonical_handles,
        );
    }

    pub unsafe fn is_detached(this: *mut Self) -> bool {
        NativeContext::IsDetached(
            JSFunction::native_context((*this).toplevel_function_.internal_op_arrow_const_e867b().op_arrow())
                .op_arrow(),
        )
    }

    pub unsafe fn DetachCanonicalHandles(this: *mut Self) -> unique_ptr_CanonicalHandlesMap {
        unique_ptr_CanonicalHandlesMap::new(&raw mut (*this).canonical_handles_)
    }
}

#[inline]
pub unsafe fn FlagsMightEnableMaglevTracing() -> bool {
    FlagValues::code_comments.to_bool()
        || (*v8_flags.p()).print_maglev_code.to_bool()
        || (*v8_flags.p()).print_maglev_graph.to_bool()
        || (*v8_flags.p()).print_maglev_graphs.to_bool()
        || (*v8_flags.p()).trace_maglev_escape_analysis.to_bool()
        || (*v8_flags.p()).trace_maglev_graph_building.to_bool()
        || (*v8_flags.p()).trace_maglev_inlining.to_bool()
        || (*v8_flags.p()).trace_turbo_inlining.to_bool()
        || (*v8_flags.p()).trace_maglev_phi_untagging.to_bool()
        || (*v8_flags.p()).trace_maglev_regalloc.to_bool()
        || (*v8_flags.p()).trace_maglev_truncation.to_bool()
        || (*v8_flags.p()).trace_maglev_kna.to_bool()
        || (*v8_flags.p()).trace_maglev_graph_optimizer.to_bool()
        || (*v8_flags.p()).trace_maglev_kna_processor.to_bool()
        || (*v8_flags.p()).turbolev_trace_loop_peeling.to_bool()
        || (*v8_flags.p()).trace_turbolev_escape_analysis.to_bool()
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
    pub unsafe fn ForMaglev() -> Self {
        // can_speculative_additive_safe_int
        // trace_loop_peeling
        // trace_escape_analysis
        // enable_truncated_int32_phis
        Self {
            can_speculative_additive_safe_int: false,
            trace_inlining: (*v8_flags.p()).trace_maglev_inlining.to_bool(),
            trace_loop_peeling: false,
            trace_escape_analysis: false,
            is_non_eager_inlining_enabled: (*v8_flags.p()).maglev_non_eager_inlining.to_bool(),
            is_inline_api_calls_enabled: (*v8_flags.p()).maglev_inline_api_calls.to_bool(),
            enable_truncated_int32_phis: false,
            max_eager_inlined_bytecode: (*v8_flags.p()).max_maglev_eager_inlined_bytecode_size.to_i32(),
            max_inlined_bytecode_size: (*v8_flags.p()).max_maglev_inlined_bytecode_size.to_i32(),
            max_inlined_bytecode_size_small: (*v8_flags.p()).max_maglev_inlined_bytecode_size_small.to_i32(),
            max_inlined_bytecode_size_small_with_heapnum_in_out: (*v8_flags.p())
                .max_maglev_inlined_bytecode_size_small_with_heapnum_in_out
                .to_i32(),
            max_inlined_bytecode_size_cumulative: (*v8_flags.p()).max_maglev_inlined_bytecode_size_cumulative.to_i32(),
            max_inlined_bytecode_size_small_total: (*v8_flags.p())
                .max_maglev_inlined_bytecode_size_small_total
                .to_i32(),
            max_inline_depth: (*v8_flags.p()).max_maglev_inline_depth.to_i32(),
            max_inline_depth_small: (*v8_flags.p()).max_maglev_hard_inline_depth.to_i32(),
            min_inlining_frequency: (*v8_flags.p()).min_maglev_inlining_frequency.to_f64(),
        }
    }

    #[inline]
    pub unsafe fn ForTurbolev() -> Self {
        // can_speculative_additive_safe_int
        // TODO(victorgomes): Inline API calls are still not supported by
        // Turbolev.
        // is_inline_api_calls_enabled
        Self {
            can_speculative_additive_safe_int: Is64()
                && (*v8_flags.p()).turbolev_additive_safe_int_feedback.to_bool()
                && (*v8_flags.p()).turbolev_non_eager_inlining.to_bool(),
            trace_inlining: (*v8_flags.p()).trace_turbo_inlining.to_bool(),
            trace_loop_peeling: (*v8_flags.p()).turbolev_trace_loop_peeling.to_bool(),
            trace_escape_analysis: (*v8_flags.p()).trace_turbolev_escape_analysis.to_bool(),
            is_non_eager_inlining_enabled: (*v8_flags.p()).turbolev_non_eager_inlining.to_bool(),
            is_inline_api_calls_enabled: false,
            enable_truncated_int32_phis: (*v8_flags.p()).turbolev_truncated_int32_phis.to_bool(),
            max_eager_inlined_bytecode: (*v8_flags.p()).max_turbolev_eager_inlined_bytecode_size.to_i32(),
            max_inlined_bytecode_size: (*v8_flags.p()).max_inlined_bytecode_size.to_i32(),
            max_inlined_bytecode_size_small: (*v8_flags.p()).max_inlined_bytecode_size_small.to_i32(),
            max_inlined_bytecode_size_small_with_heapnum_in_out: (*v8_flags.p())
                .max_inlined_bytecode_size_small_with_heapnum_in_out
                .to_i32(),
            max_inlined_bytecode_size_cumulative: (*v8_flags.p()).max_inlined_bytecode_size_cumulative.to_i32(),
            max_inlined_bytecode_size_small_total: (*v8_flags.p()).max_inlined_bytecode_size_small_total.to_i32(),
            max_inline_depth: (*v8_flags.p()).max_turbolev_inline_depth.to_i32(),
            max_inline_depth_small: (*v8_flags.p()).max_turbolev_inline_depth.to_i32(),
            min_inlining_frequency: (*v8_flags.p()).min_inlining_frequency.to_f64(),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevCompilationInfo {
    pub zone_: __Cr_optional_695cf<Zone, __optional_move_base_Zone_0>,
    pub zone_ptr_: *mut Zone,
    pub broker_: *mut JSHeapBroker,
    /// Must be initialized late since it requires an initialized heap broker.
    pub toplevel_compilation_unit_: *mut MaglevCompilationUnit,
    pub toplevel_function_: Handle<JSFunction>,
    pub function_name_: string,
    pub code_: Handle<Code>,
    pub osr_offset_: BytecodeOffset,
    pub trace_id_: u16,
    pub optimization_id_: i32,
    /// True if this MaglevCompilationInfo owns its broker and false otherwise. In
    /// particular, when used as Turboshaft front-end, this will use Turboshaft's
    /// broker.
    pub owns_broker_: bool,
    /// When this MaglevCompilationInfo is created to be used in Turboshaft's
    /// frontend, {is_turbolev} is true.
    pub is_turbolev_: bool,
    /// True if some inlinees were skipped due to total size constraints.
    pub could_not_inline_all_candidates_: bool,
    pub is_tracing_enabled_: bool,
    pub trace_json_enabled_: bool,
    pub graph_labeller_: unique_ptr_MaglevGraphLabeller,
    /// Produced off-thread during ExecuteJobImpl.
    pub code_generator_: unique_ptr_MaglevCodeGenerator,
    pub flags_: CompilationFlags,
    pub collect_source_positions_: bool,
    /// If enabled, the generated code can rely on the function context to be a
    /// constant (known at compile-time). This opens new optimization
    /// opportunities, but prevents code sharing between different function
    /// contexts.
    pub specialize_to_function_context_: bool,
    /// 1) PersistentHandles created via PersistentHandlesScope inside of
    ///    CompilationHandleScope.
    /// 2) Owned by MaglevCompilationInfo.
    /// 3) Owned by the broker's LocalHeap when entering the LocalHeapScope.
    /// 4) Back to MaglevCompilationInfo when exiting the LocalHeapScope.
    ///
    /// TODO(jgruber,v8:7700): Update this comment:
    ///
    /// In normal execution it gets destroyed when PipelineData gets destroyed.
    /// There is a special case in GenerateCodeForTesting where the JSHeapBroker
    /// will not be retired in that same method. In this case, we need to re-attach
    /// the PersistentHandles container to the JSHeapBroker.
    pub ph_: unique_ptr_PersistentHandles,
    /// Canonical handles follow the same path as described by the persistent
    /// handles above. The only difference is that is created in the
    /// CanonicalHandleScope(i.e step 1) is different).
    pub canonical_handles_: unique_ptr_CanonicalHandlesMap,
}

impl MaglevCompilationInfo {
    #[inline]
    pub unsafe fn NewForTurbolev(
        isolate: *mut Isolate,
        broker: *mut JSHeapBroker,
        function: Handle<JSFunction>,
        shared: Handle<SharedFunctionInfo>,
        bytecode: Handle<BytecodeArray>,
        osr_offset: BytecodeOffset,
        specialize_to_function_context: bool,
        function_name: *mut string,
    ) -> unique_ptr_MaglevCompilationInfo {
        // Doesn't use make_unique due to the private ctor.
        rt::temp!(t_2, __Cr_optional_695cf<string, __optional_move_base_string_0>);
        let p_1 = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::ctor(
            p_1,
            isolate,
            function,
            osr_offset,
            __Cr_optional_15d95::<*mut JSHeapBroker>::__Cr_new_T_389_124fd(broker),
            __Cr_optional_15d95::<bool>::__Cr_new_T_389_124fd(specialize_to_function_context),
            /* is_turbolev= */ true,
            {
                __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_ctor_string_ref_389_f6363(
                    t_2.p(),
                    function_name,
                );
                t_2.live()
            },
            MaybeHandle::<SharedFunctionInfo>::new_T_39::<SharedFunctionInfo>(shared),
            MaybeHandle::<BytecodeArray>::new_T_39::<BytecodeArray>(bytecode),
        );
        unique_ptr_MaglevCompilationInfo::new_165(p_1)
    }

    #[inline]
    pub unsafe fn New(
        isolate: *mut Isolate,
        function: Handle<JSFunction>,
        osr_offset: BytecodeOffset,
    ) -> unique_ptr_MaglevCompilationInfo {
        // Doesn't use make_unique due to the private ctor.
        rt::temp!(t_2, __Cr_optional_695cf<string, __optional_move_base_string_0>);
        let p_1 = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::ctor(
            p_1,
            isolate,
            function,
            osr_offset,
            __Cr_optional_15d95::<*mut JSHeapBroker>::__Cr_new_nullopt_t_f4201(nullopt),
            __Cr_optional_15d95::<bool>::__Cr_new_nullopt_t_a7b26(nullopt),
            false,
            {
                *t_2.p() =
                    __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_new_nullopt_t_77985(nullopt);
                t_2.live()
            },
            MaybeHandle::<SharedFunctionInfo>::new(),
            MaybeHandle::<BytecodeArray>::new(),
        );
        unique_ptr_MaglevCompilationInfo::new_165(p_1)
    }

    #[inline]
    pub unsafe fn zone(this: *mut Self) -> *mut Zone { (*this).zone_ptr_ }

    #[inline]
    pub unsafe fn broker(this: *const Self) -> *mut JSHeapBroker { (*this).broker_ }

    #[inline]
    pub unsafe fn toplevel_compilation_unit(this: *const Self) -> *mut MaglevCompilationUnit {
        (*this).toplevel_compilation_unit_
    }

    #[inline]
    pub unsafe fn toplevel_function(this: *const Self) -> Handle<JSFunction> { (*this).toplevel_function_ }

    #[inline]
    pub unsafe fn function_name(this: *const Self) -> *const string { &raw const (*this).function_name_ }

    #[inline]
    pub unsafe fn toplevel_osr_offset(this: *const Self) -> BytecodeOffset { (*this).osr_offset_ }

    #[inline]
    pub unsafe fn toplevel_is_osr(this: *const Self) -> bool { (*this).osr_offset_.op_ne(BytecodeOffset::None_()) }

    #[inline]
    pub unsafe fn set_code(this: *mut Self, code: Handle<Code>) { (*this).code_ = code; }

    #[inline]
    pub unsafe fn get_code(this: *mut Self) -> MaybeHandle<Code> {
        MaybeHandle::<Code>::new_T_39::<Code>((*this).code_)
    }

    #[inline]
    pub unsafe fn is_turbolev(this: *const Self) -> bool { (*this).is_turbolev_ }

    #[inline]
    pub unsafe fn is_tracing_enabled(this: *const Self) -> bool { (*this).is_tracing_enabled_ }

    #[inline]
    pub unsafe fn trace_json_enabled(this: *const Self) -> bool { (*this).trace_json_enabled_ }

    #[inline]
    pub unsafe fn has_graph_labeller(this: *const Self) -> bool { (*this).graph_labeller_.to_bool() }

    #[inline]
    pub unsafe fn graph_labeller(this: *const Self) -> *mut MaglevGraphLabeller { (*this).graph_labeller_.get() }

    #[inline]
    pub unsafe fn code_generator(this: *const Self) -> *mut MaglevCodeGenerator { (*this).code_generator_.get() }

    #[inline]
    pub unsafe fn collect_source_positions(this: *const Self) -> bool { (*this).collect_source_positions_ }

    #[inline]
    pub unsafe fn specialize_to_function_context(this: *const Self) -> bool { (*this).specialize_to_function_context_ }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> *const CompilationFlags { &raw const (*this).flags_ }

    #[inline]
    pub unsafe fn trace_id(this: *const Self) -> u16 { (*this).trace_id_ }

    #[inline]
    pub unsafe fn optimization_id(this: *const Self) -> i32 { (*this).optimization_id_ }

    #[inline]
    pub unsafe fn set_optimization_id(this: *mut Self, id: i32) { (*this).optimization_id_ = id; }

    #[inline]
    pub unsafe fn could_not_inline_all_candidates(this: *mut Self) -> bool { (*this).could_not_inline_all_candidates_ }

    #[inline]
    pub unsafe fn set_could_not_inline_all_candidates(this: *mut Self) {
        (*this).could_not_inline_all_candidates_ = true;
    }

    /// Storing the raw pointer to the CanonicalHandlesMap is generally not safe.
    /// Use DetachCanonicalHandles() to transfer ownership instead.
    /// We explicitly allow the JSHeapBroker to store the raw pointer as it is
    /// guaranteed that the MaglevCompilationInfo's lifetime exceeds the lifetime
    /// of the broker.
    #[inline]
    pub unsafe fn canonical_handles(this: *mut Self) -> *mut internal_IdentityMap_77165<*mut usize> {
        (*this).canonical_handles_.get()
    }
}
