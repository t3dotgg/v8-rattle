// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-compilation-unit.cc, src/maglev/maglev-compilation-unit.h

use std::ptr;
use crate::instance_types;
use crate::lib::optional::{NULLOPT, OptionalMoveBaseContextRef, nullopt_t, optional, optional_2};
use crate::lib::utility::{make_pair, pair};
use crate::src::base::logging::check;
use crate::src::common::globals::ScopeType;
use crate::src::compiler::heap_refs::{
    ArrowOperatorHelper, BytecodeArrayRef, ContextRef, FeedbackCellRef, FeedbackVectorRef, HeapObjectRef,
    JSFunctionRef, MapRef, ObjectRef, OptionalBytecodeArrayRef, OptionalContextRef, OptionalFeedbackCellRef,
    OptionalScopeInfoRef, OptionalSharedFunctionInfoRef, ScopeInfoRef, SharedFunctionInfoRef,
};
use crate::src::compiler::js_heap_broker::{JSHeapBroker, make_ref, make_ref_assume_memory_fence_handle, make_ref_handle};
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::maglev::maglev_compilation_info::MaglevCompilationInfo;
use crate::src::maglev::maglev_graph_labeller::MaglevGraphLabeller;
use crate::src::maglev::maglev_ir::{CreateClosure, FastCreateClosure, HeapConstant, Node, NodeBase, ValueNode};
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::tagged::Tagged;
use crate::src::utils::utils::BytecodeOffset;
use crate::src::zone::zone::Zone;
#[cfg(feature = "dchecks")]
use crate::{src::compiler::heap_refs::eq_object_ref};

/// Bundles a static ScopeInfoRef with the distance (in Context::previous() hops)
/// from this scope to MaglevCompilationUnit::specialization_context().
/// - If specialization_context_distance() has a value, walking outward that many
///   steps reaches the unit's specialization context.
/// - If specialization_context_distance() is std::nullopt (stored compactly as
///   NO_DISTANCE to keep sizeof(ContextScopeInfo) == 16), either the unit has no
///   specialization context, or we have walked outward past the specialization
///   context.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextScopeInfo {
    pub scope_info: OptionalScopeInfoRef,
    pub specialization_context_distance: usize,
}

impl ContextScopeInfo {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { scope_info: OptionalScopeInfoRef::new(), specialization_context_distance: Self::NO_DISTANCE }
    }

    /// NOLINT(runtime/explicit)
    #[inline]
    pub unsafe fn from_nullopt_t(p1: nullopt_t) -> Self {
        Self { scope_info: OptionalScopeInfoRef::new(), specialization_context_distance: Self::NO_DISTANCE }
    }

    #[inline]
    pub unsafe fn with_scope_info(
        scope_info: OptionalScopeInfoRef,
        specialization_context_distance: optional<usize>,
    ) -> Self {
        Self {
            scope_info,
            specialization_context_distance: if scope_info.has_value() {
                optional::<usize>::value_or_usize_usize(
                    &raw const specialization_context_distance,
                    NO_DISTANCE_STATIC.p(),
                )
            } else {
                Self::NO_DISTANCE
            },
        }
    }

    #[inline]
    pub unsafe fn has_value(self) -> bool { self.scope_info.has_value() }

    #[inline]
    pub unsafe fn value(self) -> ScopeInfoRef { self.scope_info.value() }

    #[inline]
    pub unsafe fn to_scope_info_ref(self) -> ScopeInfoRef { self.value() }

    #[inline]
    pub unsafe fn has_outer_scope_info(self) -> bool {
        ScopeInfoRef::has_outer_scope_info(ArrowOperatorHelper::arrow(&mut self.scope_info.arrow()))
    }

    #[inline]
    pub unsafe fn has_context_extension_slot(self) -> bool {
        ScopeInfoRef::has_context_extension_slot(ArrowOperatorHelper::arrow(&mut self.scope_info.arrow()))
    }

    #[inline]
    pub unsafe fn scope_type(self) -> ScopeType {
        ScopeInfoRef::scope_type(ArrowOperatorHelper::arrow(&mut self.scope_info.arrow()))
    }

    #[inline]
    pub unsafe fn specialization_context_distance(this: *const Self) -> optional<usize> {
        if !(*this).has_value() || (*this).specialization_context_distance == Self::NO_DISTANCE {
            return optional::<usize>::from_nullopt_t_nullopt_t(NULLOPT);
        }
        optional::from_value_2((*this).specialization_context_distance)
    }

    #[inline]
    pub unsafe fn push(self, inner_scope: ScopeInfoRef) -> Self {
        let mut inner_dist = optional::<usize>::new_2();
        if self.specialization_context_distance != Self::NO_DISTANCE {
            inner_dist = optional::from_value(self.specialization_context_distance.wrapping_add(1));
        }
        Self::with_scope_info(OptionalScopeInfoRef::from_ref_scope_info_ref(inner_scope), inner_dist)
    }

    #[inline]
    pub unsafe fn outer_scope_info(self, broker: *mut JSHeapBroker) -> Self {
        rt::dcheck!(self.has_value());
        rt::dcheck!(self.has_outer_scope_info());
        let mut outer_dist = optional::<usize>::new_2();
        if self.specialization_context_distance != Self::NO_DISTANCE {
            rt::dcheck!(self.specialization_context_distance > 0);
            outer_dist = optional::from_value(self.specialization_context_distance.wrapping_sub(1));
        }
        Self::with_scope_info(
            OptionalScopeInfoRef::from_ref_scope_info_ref(ScopeInfoRef::outer_scope_info(
                ArrowOperatorHelper::arrow(&mut self.scope_info.arrow()),
                broker,
            )),
            outer_dist,
        )
    }

    pub const NO_DISTANCE: usize = usize::MAX;
}

pub static NO_DISTANCE_STATIC: rt::Const<usize> = rt::Const::new(ContextScopeInfo::NO_DISTANCE);

/// Per-unit data, i.e. once per top-level function and once per inlined
/// function.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevCompilationUnit {
    pub info: *mut MaglevCompilationInfo,
    pub caller: *const MaglevCompilationUnit,
    pub shared_function_info: OptionalSharedFunctionInfoRef,
    pub bytecode: OptionalBytecodeArrayRef,
    pub feedback_cell: OptionalFeedbackCellRef,
    pub specialization_context: OptionalContextRef,
    pub incoming_context_scope_info: ContextScopeInfo,
    pub register_count: i32,
    pub parameter_count: u16,
    pub max_arguments: u16,
    pub inlining_depth: i32,
}

impl MaglevCompilationUnit {
    #[inline]
    pub unsafe fn make(zone: *mut Zone, info: *mut MaglevCompilationInfo, function: Handle<JSFunction>) -> *mut Self {
        Zone::make_maglev_compilation_unit(zone, info, DirectHandle::from_handle(function))
    }

    #[inline]
    pub unsafe fn make_direct_handle(
        zone: *mut Zone,
        info: *mut MaglevCompilationInfo,
        function: DirectHandle<JSFunction>,
        shared_function_info: Handle<SharedFunctionInfo>,
        bytecode: Handle<BytecodeArray>,
    ) -> *mut Self {
        Zone::make_maglev_compilation_unit_shared_function_info(zone, info, function, shared_function_info, bytecode)
    }

    #[inline]
    pub unsafe fn new_inner(
        zone: *mut Zone,
        caller: *const Self,
        shared_function_info: SharedFunctionInfoRef,
        feedback_cell: FeedbackCellRef,
        context: *mut ValueNode,
        function: *mut ValueNode,
    ) -> *mut Self {
        Zone::make_maglev_compilation_unit_shared_function_info_ref(
            zone,
            Self::info(caller),
            caller,
            shared_function_info,
            feedback_cell,
            context,
            function,
            OptionalBytecodeArrayRef::from_nullopt_t(NULLOPT),
        )
    }

    #[inline]
    pub unsafe fn new_dummy(
        zone: *mut Zone,
        caller: *const Self,
        register_count: i32,
        parameter_count: u16,
        max_arguments: u16,
    ) -> *mut Self {
        Zone::make_maglev_compilation_unit_i32(
            zone,
            Self::info(caller),
            caller,
            register_count,
            parameter_count,
            max_arguments,
        )
    }

    #[inline]
    pub unsafe fn info(this: *const Self) -> *mut MaglevCompilationInfo { (*this).info }

    #[inline]
    pub unsafe fn caller(this: *const Self) -> *const Self { (*this).caller }

    #[inline]
    pub unsafe fn register_count(this: *const Self) -> i32 { (*this).register_count }

    #[inline]
    pub unsafe fn parameter_count(this: *const Self) -> u16 { (*this).parameter_count }

    #[inline]
    pub unsafe fn max_arguments(this: *const Self) -> u16 { (*this).max_arguments }

    #[inline]
    pub unsafe fn inlining_depth(this: *const Self) -> i32 { (*this).inlining_depth }

    #[inline]
    pub unsafe fn is_inline(this: *const Self) -> bool { (*this).inlining_depth != 0 }

    #[inline]
    pub unsafe fn shared_function_info(this: *const Self) -> SharedFunctionInfoRef {
        (*this).shared_function_info.value()
    }

    #[inline]
    pub unsafe fn is_dummy(this: *const Self) -> bool { !(*this).bytecode.has_value() }

    #[inline]
    pub unsafe fn bytecode(this: *const Self) -> BytecodeArrayRef { (*this).bytecode.value() }

    #[inline]
    pub unsafe fn feedback_cell(this: *const Self) -> FeedbackCellRef { (*this).feedback_cell.value() }

    #[inline]
    pub unsafe fn feedback(this: *const Self) -> FeedbackVectorRef {
        FeedbackCellRef::feedback_vector(&Self::feedback_cell(this), Self::broker(this)).value()
    }

    #[inline]
    // DCHECK(specialization_context_initialized);
    pub unsafe fn specialization_context(this: *const Self) -> OptionalContextRef { (*this).specialization_context }

    #[inline]
    // DCHECK(specialization_context_initialized);
    pub unsafe fn incoming_context_scope_info(this: *const Self) -> ContextScopeInfo {
        (*this).incoming_context_scope_info
    }

    pub unsafe fn construct(this: *mut Self, info: *mut MaglevCompilationInfo, function: DirectHandle<JSFunction>) {
        Self::construct_with_caller_and_shared_function_info(
            this,
            info,
            ptr::null(),
            make_ref_handle(
                MaglevCompilationInfo::broker(info),
                JSHeapBroker::canonical_persistent_handle(
                    MaglevCompilationInfo::broker(info),
                    JSFunction::shared(function.arrow().arrow().arrow()),
                ),
            ),
            make_ref_handle(
                MaglevCompilationInfo::broker(info),
                JSHeapBroker::canonical_persistent_handle(
                    MaglevCompilationInfo::broker(info),
                    JSFunction::raw_feedback_cell(function.arrow().arrow().arrow()),
                ),
            ),
            ptr::null_mut(),
            ptr::null_mut(),
            OptionalBytecodeArrayRef::from_nullopt_t(NULLOPT),
        );
        rt::dcheck!(JSHeapBroker::is_main_thread(MaglevCompilationInfo::broker(info)));
    }

    pub unsafe fn construct_with_shared_function_info(
        this: *mut Self,
        info: *mut MaglevCompilationInfo,
        function: DirectHandle<JSFunction>,
        shared_function_info: Handle<SharedFunctionInfo>,
        bytecode: Handle<BytecodeArray>,
    ) {
        Self::construct_with_caller_and_shared_function_info(
            this,
            info,
            ptr::null(),
            make_ref_handle(MaglevCompilationInfo::broker(info), shared_function_info),
            make_ref::<FeedbackCell, _, _>(
                MaglevCompilationInfo::broker(info),
                JSFunction::raw_feedback_cell(function.arrow().arrow().arrow()),
            ),
            ptr::null_mut(),
            ptr::null_mut(),
            OptionalBytecodeArrayRef::from_ref_bytecode_array_ref(make_ref_handle(
                MaglevCompilationInfo::broker(info),
                bytecode,
            )),
        );
        // DCHECK(info->broker()->IsCanonicalHandle(shared_function_info));
        // DCHECK(info->broker()->IsCanonicalHandle(bytecode));
    }

    pub unsafe fn construct_with_caller_and_shared_function_info(
        this: *mut Self,
        info: *mut MaglevCompilationInfo,
        caller: *const Self,
        shared_function_info: SharedFunctionInfoRef,
        feedback_cell: FeedbackCellRef,
        context: *mut ValueNode,
        function: *mut ValueNode,
        bytecode: OptionalBytecodeArrayRef,
    ) {
        (*this).info = info;
        (*this).caller = caller;
        (*this).shared_function_info =
            OptionalSharedFunctionInfoRef::from_ref_shared_function_info_ref(shared_function_info);
        (*this).bytecode = OptionalBytecodeArrayRef::from_ref_bytecode_array_ref(if bytecode.has_value() {
            bytecode.value()
        } else {
            SharedFunctionInfoRef::get_bytecode_array(&raw const shared_function_info, Self::broker(this))
        });
        (*this).feedback_cell = OptionalFeedbackCellRef::from_ref_feedback_cell_ref(feedback_cell);
        (*this).specialization_context = OptionalContextRef::new();
        (*this).incoming_context_scope_info = ContextScopeInfo::new();
        (*this).register_count =
            BytecodeArrayRef::register_count(ArrowOperatorHelper::arrow(&mut (*this).bytecode.arrow()));
        (*this).parameter_count =
            BytecodeArrayRef::parameter_count(ArrowOperatorHelper::arrow(&mut (*this).bytecode.arrow()));
        (*this).max_arguments =
            BytecodeArrayRef::max_arguments(ArrowOperatorHelper::arrow(&mut (*this).bytecode.arrow()));
        (*this).inlining_depth = if caller.is_null() { 0 } else { (*caller).inlining_depth.wrapping_add(1) };
        // Check that the parameter count in the bytecode and in the shared function
        // info are consistent.
        // DCHECK_EQ(bytecode->parameter_count(), shared_function_info
        //     .internal_formal_parameter_count_with_receiver_deprecated());
        if !caller.is_null() {
            Self::initialize_specialization_context_for_inlined(this, context, function);
        }
    }
}

pub unsafe fn get_incoming_context_scope_info(
    broker: *mut JSHeapBroker,
    shared_function_info: SharedFunctionInfoRef,
) -> pair<ScopeInfoRef, bool> {
    let mut scope_info = SharedFunctionInfoRef::scope_info(&raw const shared_function_info, broker);
    if ScopeInfoRef::has_outer_scope_info(&raw const scope_info) {
        scope_info = ScopeInfoRef::outer_scope_info(&raw const scope_info, broker);
        check!(ScopeInfoRef::has_context(&raw const scope_info), c"scope_info.HasContext()");
        return pair::with_u1(scope_info, true);
    }
    let a = SharedFunctionInfoRef::is_toplevel(&raw const shared_function_info)
        && ScopeInfoRef::has_context(&raw const scope_info);
    pair::with_u1(scope_info, a)
}

pub unsafe fn find_module_or_script_context(
    broker: *mut JSHeapBroker,
    mut current: ContextRef,
) -> optional_2<pair<ContextRef, usize>, OptionalMoveBaseContextRef> {
    let mut dist: usize = 0;
    loop {
        let instance_type = MapRef::instance_type(&HeapObjectRef::map(&raw const current.base, broker));
        if instance_type == instance_types::NATIVE_CONTEXT_TYPE {
            return optional_2::from_nullopt_t(NULLOPT);
        }
        if instance_type == instance_types::MODULE_CONTEXT_TYPE || instance_type == instance_types::SCRIPT_CONTEXT_TYPE
        {
            return optional_2::<pair<ContextRef, usize>, OptionalMoveBaseContextRef>::from_value(make_pair(
                current, dist,
            ));
        }
        let mut step: usize = 1;
        current = ContextRef::previous(&raw const current, broker, &raw mut step);
        if step != 0 {
            return optional_2::from_nullopt_t(NULLOPT);
        }
        dist = dist.wrapping_add(1);
    }
}

impl MaglevCompilationUnit {
    pub unsafe fn initialize_specialization_context_from_known_context(
        this: *mut Self,
        current: ContextRef,
        scope_info: ScopeInfoRef,
        has_incoming_context_scope: bool,
        specialize_to_function_context: bool,
    ) {
        let mut distance = optional::<usize>::new_2();
        if has_incoming_context_scope {
            if specialize_to_function_context {
                if MapRef::instance_type(&HeapObjectRef::map(&raw const current.base, Self::broker(this)))
                    != instance_types::NATIVE_CONTEXT_TYPE
                {
                    (*this).specialization_context = OptionalContextRef::from_ref_context_ref(current);
                    optional::<usize>::assign_value_usize(&raw mut distance, 0);
                }
            } else if V8_FLAGS.always_specialize_for_script_context.to_value() {
                let mut found = find_module_or_script_context(Self::broker(this), current);
                if optional_2::<pair<ContextRef, usize>, OptionalMoveBaseContextRef>::to_bool(&raw const found) {
                    (*this).specialization_context = OptionalContextRef::from_ref_context_ref(
                        (*optional_2::<pair<ContextRef, usize>, OptionalMoveBaseContextRef>::arrow_mut(&raw mut found))
                            .first,
                    );
                    distance = optional::from_value_ref(
                        (*optional_2::<pair<ContextRef, usize>, OptionalMoveBaseContextRef>::arrow_mut(&raw mut found))
                            .second,
                    );
                }
            }
        }
        (*this).incoming_context_scope_info =
            ContextScopeInfo::with_scope_info(OptionalScopeInfoRef::from_ref_scope_info_ref(scope_info), distance);
    }

    pub unsafe fn initialize_specialization_context_for_top_level(this: *mut Self) {
        rt::dcheck!(!Self::is_inline(this));
        // DCHECK(!specialization_context_initialized);
        let pair { first: scope_info, second: has_incoming_context_scope } =
            get_incoming_context_scope_info(Self::broker(this), (*this).shared_function_info.deref());
        if V8_FLAGS.always_specialize_for_script_context.to_value() {
            let func_ref = make_ref_assume_memory_fence_handle::<_, JSFunctionRef>(
                Self::broker(this),
                JSHeapBroker::canonical_persistent_handle_handle::<_, Tagged<JSFunction>>(
                    Self::broker(this),
                    MaglevCompilationInfo::toplevel_function((*this).info),
                ),
            );
            Self::initialize_specialization_context_from_known_context(
                this,
                JSFunctionRef::context(&raw const func_ref, Self::broker(this)),
                scope_info,
                has_incoming_context_scope,
                MaglevCompilationInfo::specialize_to_function_context((*this).info),
            );
        } else {
            (*this).incoming_context_scope_info = ContextScopeInfo::with_scope_info(
                OptionalScopeInfoRef::from_ref_scope_info_ref(scope_info),
                optional::<usize>::from_nullopt_t_nullopt_t(NULLOPT),
            );
        }
    }

    pub unsafe fn initialize_specialization_context_for_inlined(
        this: *mut Self,
        context: *mut ValueNode,
        function: *mut ValueNode,
    ) {
        rt::dcheck!(Self::is_inline(this));
        rt::dcheck!(!context.is_null());
        rt::dcheck!(!function.is_null());
        // DCHECK(!specialization_context_initialized);
        let pair { first: scope_info, second: has_incoming_context_scope } =
            get_incoming_context_scope_info(Self::broker(this), (*this).shared_function_info.deref());
        if !V8_FLAGS.always_specialize_for_script_context.to_value() || !has_incoming_context_scope {
            (*this).incoming_context_scope_info = ContextScopeInfo::with_scope_info(
                OptionalScopeInfoRef::from_ref_scope_info_ref(scope_info),
                optional::<usize>::from_nullopt_t_nullopt_t(NULLOPT),
            );
            return;
        }
        // Case 1: Inlined unit with a known constant context (e.g. a known constant
        // JSFunctionRef, which could even be from another script).
        let constant_context = NodeBase::try_cast_mut::<HeapConstant, { NodeBase::OPCODE_OF_HEAP_CONSTANT as u16 }>(
            &raw mut (*context).base.base,
        );
        if !constant_context.is_null() {
            Self::initialize_specialization_context_from_known_context(
                this,
                ObjectRef::as_context(&HeapConstant::ref_(constant_context).base),
                scope_info,
                has_incoming_context_scope,
                V8_FLAGS.maglev_function_context_specialization.to_value(),
            );
            return;
        }
        // Case 2: Closure created by us (`FastCreateClosure` / `CreateClosure`)
        // inherits the specialization context and current scope info from its
        // creation site. Note that `caller` is the compilation unit where the
        // closure is called, which may differ from the compilation unit where the
        // closure was created (e.g. when a factory function is inlined into `caller`
        // and returns a fresh closure allocated in a new FunctionContext with the
        // same ScopeInfo as `caller->specialization_context()`).
        let fast_closure = NodeBase::try_cast_mut::<
            FastCreateClosure,
            { NodeBase::OPCODE_OF_FAST_CREATE_CLOSURE as u16 },
        >(&raw mut (*function).base.base);
        if !fast_closure.is_null() {
            // DCHECK_EQ(fast_closure->shared_function_info(), *shared_function_info);
            rt::dcheck!(eq_object_ref(
                FastCreateClosure::context_scope_info(fast_closure).value().base.base,
                scope_info.base.base
            ));
            (*this).specialization_context = FastCreateClosure::specialization_context(fast_closure);
            (*this).incoming_context_scope_info = FastCreateClosure::context_scope_info(fast_closure);
            return;
        }
        let slow_closure = NodeBase::try_cast_mut::<CreateClosure, { NodeBase::OPCODE_OF_CREATE_CLOSURE as u16 }>(
            &raw mut (*function).base.base,
        );
        if !slow_closure.is_null() {
            // DCHECK_EQ(slow_closure->shared_function_info(), *shared_function_info);
            rt::dcheck!(eq_object_ref(
                CreateClosure::context_scope_info(slow_closure).value().base.base,
                scope_info.base.base
            ));
            (*this).specialization_context = CreateClosure::specialization_context(slow_closure);
            (*this).incoming_context_scope_info = CreateClosure::context_scope_info(slow_closure);
            return;
        }
        // Case 3: Dynamic closure via `FeedbackCell` cannot specialize to a
        // `FunctionContext`, so walk `caller->specialization_context()` outward to
        // find an enclosing `SCRIPT_CONTEXT_TYPE` or `MODULE_CONTEXT_TYPE`.
        let mut distance = optional::<usize>::new_2();
        if Self::specialization_context((*this).caller).has_value() {
            let mut found =
                find_module_or_script_context(Self::broker(this), Self::specialization_context((*this).caller).deref());
            if optional_2::<pair<ContextRef, usize>, OptionalMoveBaseContextRef>::to_bool(&raw const found) {
                let outer_scope = ContextRef::scope_info(
                    &raw const (*optional_2::<pair<ContextRef, usize>, OptionalMoveBaseContextRef>::arrow_mut(
                        &raw mut found,
                    ))
                    .first,
                    Self::broker(this),
                );
                let mut curr = scope_info;
                let mut dist: usize = 0;
                loop {
                    if ObjectRef::equals(&raw const curr.base.base, outer_scope.base.base) {
                        (*this).specialization_context = OptionalContextRef::from_ref_context_ref(
                            (*optional_2::<pair<ContextRef, usize>, OptionalMoveBaseContextRef>::arrow_mut(
                                &raw mut found,
                            ))
                            .first,
                        );
                        distance = optional::from_value_ref(dist);
                        break;
                    }
                    if !ScopeInfoRef::has_outer_scope_info(&raw const curr) {
                        break;
                    }
                    curr = ScopeInfoRef::outer_scope_info(&raw const curr, Self::broker(this));
                    dist = dist.wrapping_add(1);
                }
            }
        }
        (*this).incoming_context_scope_info =
            ContextScopeInfo::with_scope_info(OptionalScopeInfoRef::from_ref_scope_info_ref(scope_info), distance);
    }

    pub unsafe fn construct_with_caller(
        this: *mut Self,
        info: *mut MaglevCompilationInfo,
        caller: *const Self,
        register_count: i32,
        parameter_count: u16,
        max_arguments: u16,
    ) {
        (*this).info = info;
        (*this).caller = caller;
        (*this).shared_function_info = OptionalSharedFunctionInfoRef::new();
        (*this).bytecode = OptionalBytecodeArrayRef::new();
        (*this).feedback_cell = OptionalFeedbackCellRef::new();
        (*this).specialization_context = OptionalContextRef::new();
        (*this).incoming_context_scope_info = ContextScopeInfo::new();
        (*this).register_count = register_count;
        (*this).parameter_count = parameter_count;
        (*this).max_arguments = max_arguments;
        (*this).inlining_depth = if caller.is_null() { 0 } else { (*caller).inlining_depth.wrapping_add(1) };
    }

    pub unsafe fn broker(this: *const Self) -> *mut JSHeapBroker { MaglevCompilationInfo::broker((*this).info) }

    pub unsafe fn zone(this: *const Self) -> *mut Zone { MaglevCompilationInfo::zone((*this).info) }

    pub unsafe fn has_graph_labeller(this: *const Self) -> bool {
        MaglevCompilationInfo::has_graph_labeller((*this).info)
    }

    // DCHECK(has_graph_labeller());
    pub unsafe fn graph_labeller(this: *const Self) -> *mut MaglevGraphLabeller {
        MaglevCompilationInfo::graph_labeller((*this).info)
    }

    pub unsafe fn is_tracing_enabled(this: *const Self) -> bool {
        MaglevCompilationInfo::is_tracing_enabled((*this).info)
    }

    pub unsafe fn register_node_in_graph_labeller(this: *mut Self, node: *const Node) {
        if Self::has_graph_labeller(this) {
            MaglevGraphLabeller::register_node(Self::graph_labeller(this), node as *const NodeBase);
        }
    }

    pub unsafe fn get_top_level_compilation_unit(this: *const Self) -> *const Self {
        let mut unit = this;
        while Self::is_inline(unit) {
            unit = Self::caller(unit);
        }
        unit
    }

    pub unsafe fn is_osr(this: *const Self) -> bool {
        (*this).inlining_depth == 0 && MaglevCompilationInfo::toplevel_is_osr((*this).info)
    }

    pub unsafe fn osr_offset(this: *const Self) -> BytecodeOffset {
        if Self::is_osr(this) {
            MaglevCompilationInfo::toplevel_osr_offset((*this).info)
        } else {
            BytecodeOffset::none()
        }
    }
}
