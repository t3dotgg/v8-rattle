// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-compilation-unit.cc, src/maglev/maglev-compilation-unit.h

use crate::instance_types;
use crate::lib::optional::{NULLOPT, OptionalMoveBaseContextRef, nullopt_t, optional, optional_2};
use crate::lib::utility::{make_pair, pair};
use crate::src::base::logging::check;
use crate::src::common::globals::ScopeType;
use crate::src::compiler::heap_refs::{
    BytecodeArrayRef, ContextRef, FeedbackCellRef, FeedbackVectorRef, JSFunctionRef, OptionalBytecodeArrayRef,
    OptionalContextRef, OptionalFeedbackCellRef, OptionalScopeInfoRef, OptionalSharedFunctionInfoRef, ScopeInfoRef,
    SharedFunctionInfoRef,
};
use crate::src::compiler::js_heap_broker::{JSHeapBroker, make_ref, make_ref_assume_memory_fence_handle, make_ref_handle};
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle_2};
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
use rt::{Place as _, Ptr, Text as _};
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
        specialization_context_distance: optional_2<usize>,
    ) -> Self {
        Self {
            scope_info,
            specialization_context_distance: if scope_info.has_value() {
                specialization_context_distance.value_or(NO_DISTANCE_STATIC.p())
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
        Ptr::to(&mut self.scope_info.arrow()).arrow().has_outer_scope_info()
    }

    #[inline]
    pub unsafe fn has_context_extension_slot(self) -> bool {
        Ptr::to(&mut self.scope_info.arrow()).arrow().has_context_extension_slot()
    }

    #[inline]
    pub unsafe fn scope_type(self) -> ScopeType { Ptr::to(&mut self.scope_info.arrow()).arrow().scope_type() }

    #[inline]
    pub unsafe fn specialization_context_distance(&self) -> optional_2<usize> {
        if !self.has_value() || self.specialization_context_distance == Self::NO_DISTANCE {
            return optional_2::from_nullopt_t(NULLOPT);
        }
        optional_2::from_value_2(self.specialization_context_distance)
    }

    #[inline]
    pub unsafe fn push(self, inner_scope: ScopeInfoRef) -> Self {
        let mut inner_dist = optional_2::<usize>::new();
        if self.specialization_context_distance != Self::NO_DISTANCE {
            inner_dist = optional_2::from_value(self.specialization_context_distance.wrapping_add(1));
        }
        Self::with_scope_info(OptionalScopeInfoRef::from_ref_scope_info_ref(inner_scope), inner_dist)
    }

    #[inline]
    pub unsafe fn outer_scope_info(self, broker: Ptr<JSHeapBroker>) -> Self {
        rt::dcheck!(self.has_value());
        rt::dcheck!(self.has_outer_scope_info());
        let mut outer_dist = optional_2::<usize>::new();
        if self.specialization_context_distance != Self::NO_DISTANCE {
            rt::dcheck!(self.specialization_context_distance > 0);
            outer_dist = optional_2::from_value(self.specialization_context_distance.wrapping_sub(1));
        }
        Self::with_scope_info(
            OptionalScopeInfoRef::from_ref_scope_info_ref(
                Ptr::to(&mut self.scope_info.arrow()).arrow().outer_scope_info(broker),
            ),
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
    pub info: Ptr<MaglevCompilationInfo>,
    pub caller: Ptr<MaglevCompilationUnit>,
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
    pub unsafe fn make(
        zone: Ptr<Zone>,
        info: Ptr<MaglevCompilationInfo>,
        shared_function_info: SharedFunctionInfoRef,
        feedback_cell: FeedbackCellRef,
        bytecode: BytecodeArrayRef,
    ) -> Ptr<Self> {
        zone.make_maglev_compilation_unit_shared_function_info_ref(
            info,
            Ptr::null(),
            shared_function_info,
            feedback_cell,
            Ptr::null(),
            Ptr::null(),
            OptionalBytecodeArrayRef::from_ref_bytecode_array_ref(bytecode),
        )
    }

    #[inline]
    pub unsafe fn make_js_function(
        zone: Ptr<Zone>,
        info: Ptr<MaglevCompilationInfo>,
        function: DirectHandle<JSFunction>,
        shared_function_info: Handle_2<SharedFunctionInfo>,
        bytecode: Handle_2<BytecodeArray>,
    ) -> Ptr<Self> {
        zone.make_maglev_compilation_unit_shared_function_info(info, function, shared_function_info, bytecode)
    }

    #[inline]
    pub unsafe fn new_inner(
        zone: Ptr<Zone>,
        caller: Ptr<Self>,
        shared_function_info: SharedFunctionInfoRef,
        feedback_cell: FeedbackCellRef,
        context: Ptr<ValueNode>,
        function: Ptr<ValueNode>,
    ) -> Ptr<Self> {
        zone.make_maglev_compilation_unit_shared_function_info_ref(
            caller.info(),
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
        zone: Ptr<Zone>,
        caller: Ptr<Self>,
        register_count: i32,
        parameter_count: u16,
        max_arguments: u16,
    ) -> Ptr<Self> {
        zone.make_maglev_compilation_unit_i32(caller.info(), caller, register_count, parameter_count, max_arguments)
    }

    #[inline]
    pub unsafe fn info(&self) -> Ptr<MaglevCompilationInfo> { self.info }

    #[inline]
    pub unsafe fn caller(&self) -> Ptr<Self> { self.caller }

    /// How many copies of {shared} this unit is in, itself included.
    #[inline]
    pub unsafe fn count_copies(&self, shared: SharedFunctionInfoRef) -> i32 {
        let mut count: i32 = 0;
        let mut unit = self.p();
        while !unit.is_null() {
            if unit.shared_function_info().equals(shared.base.base) {
                count = count.wrapping_add(1);
            }
            unit = unit.caller();
        }
        count
    }

    #[inline]
    pub unsafe fn register_count(&self) -> i32 { self.register_count }

    #[inline]
    pub unsafe fn parameter_count(&self) -> u16 { self.parameter_count }

    #[inline]
    pub unsafe fn max_arguments(&self) -> u16 { self.max_arguments }

    #[inline]
    pub unsafe fn inlining_depth(&self) -> i32 { self.inlining_depth }

    #[inline]
    pub unsafe fn is_inline(&self) -> bool { self.inlining_depth != 0 }

    #[inline]
    pub unsafe fn shared_function_info(&self) -> SharedFunctionInfoRef { self.shared_function_info.value() }

    #[inline]
    pub unsafe fn is_dummy(&self) -> bool { !self.bytecode.has_value() }

    #[inline]
    pub unsafe fn bytecode(&self) -> BytecodeArrayRef { self.bytecode.value() }

    #[inline]
    pub unsafe fn feedback_cell(&self) -> FeedbackCellRef { self.feedback_cell.value() }

    #[inline]
    pub unsafe fn feedback(&self) -> FeedbackVectorRef { self.feedback_cell().feedback_vector(self.broker()).value() }

    #[inline]
    // DCHECK(specialization_context_initialized);
    pub unsafe fn specialization_context(&self) -> OptionalContextRef { self.specialization_context }

    #[inline]
    // DCHECK(specialization_context_initialized);
    pub unsafe fn incoming_context_scope_info(&self) -> ContextScopeInfo { self.incoming_context_scope_info }

    pub unsafe fn construct(
        &self,
        info: Ptr<MaglevCompilationInfo>,
        function: DirectHandle<JSFunction>,
        shared_function_info: Handle_2<SharedFunctionInfo>,
        bytecode: Handle_2<BytecodeArray>,
    ) {
        self.construct_with_caller_and_shared_function_info(
            info,
            Ptr::null(),
            make_ref_handle(info.broker(), shared_function_info),
            make_ref::<FeedbackCell, _, _>(info.broker(), function.raw_feedback_cell()),
            Ptr::null(),
            Ptr::null(),
            OptionalBytecodeArrayRef::from_ref_bytecode_array_ref(make_ref_handle(info.broker(), bytecode)),
        );
        // DCHECK(info->broker()->IsCanonicalHandle(shared_function_info));
        // DCHECK(info->broker()->IsCanonicalHandle(bytecode));
    }

    pub unsafe fn construct_with_caller_and_shared_function_info(
        &self,
        info: Ptr<MaglevCompilationInfo>,
        caller: Ptr<Self>,
        shared_function_info: SharedFunctionInfoRef,
        feedback_cell: FeedbackCellRef,
        context: Ptr<ValueNode>,
        function: Ptr<ValueNode>,
        bytecode: OptionalBytecodeArrayRef,
    ) {
        self.m().info = info;
        self.m().caller = caller;
        self.m().shared_function_info =
            OptionalSharedFunctionInfoRef::from_ref_shared_function_info_ref(shared_function_info);
        self.m().bytecode = OptionalBytecodeArrayRef::from_ref_bytecode_array_ref(if bytecode.has_value() {
            bytecode.value()
        } else {
            shared_function_info.get_bytecode_array(self.broker())
        });
        self.m().feedback_cell = OptionalFeedbackCellRef::from_ref_feedback_cell_ref(feedback_cell);
        self.m().specialization_context = OptionalContextRef::new();
        self.m().incoming_context_scope_info = ContextScopeInfo::new();
        self.m().register_count = Ptr::to(&mut self.bytecode.arrow()).arrow().register_count();
        self.m().parameter_count = Ptr::to(&mut self.bytecode.arrow()).arrow().parameter_count();
        self.m().max_arguments = Ptr::to(&mut self.bytecode.arrow()).arrow().max_arguments();
        self.m().inlining_depth = if caller.is_null() { 0 } else { caller.inlining_depth.wrapping_add(1) };
        // Check that the parameter count in the bytecode and in the shared function
        // info are consistent.
        // DCHECK_EQ(bytecode->parameter_count(), shared_function_info
        //     .internal_formal_parameter_count_with_receiver_deprecated());
        if !caller.is_null() {
            self.initialize_specialization_context_for_inlined(context, function);
        }
    }
}

pub unsafe fn get_incoming_context_scope_info(
    broker: Ptr<JSHeapBroker>,
    shared_function_info: SharedFunctionInfoRef,
) -> pair<ScopeInfoRef, bool> {
    let mut scope_info = shared_function_info.scope_info(broker);
    if scope_info.has_outer_scope_info() {
        scope_info = scope_info.outer_scope_info(broker);
        check!(scope_info.has_context(), c"scope_info.HasContext()");
        return pair::with_u1(scope_info, true);
    }
    let a = shared_function_info.is_toplevel() && scope_info.has_context();
    pair::with_u1(scope_info, a)
}

pub unsafe fn find_module_or_script_context(
    broker: Ptr<JSHeapBroker>,
    mut current: ContextRef,
) -> optional<pair<ContextRef, usize>, OptionalMoveBaseContextRef> {
    let mut dist: usize = 0;
    loop {
        let instance_type = current.map(broker).instance_type();
        if instance_type == instance_types::NATIVE_CONTEXT_TYPE {
            return optional::from_nullopt_t(NULLOPT);
        }
        if instance_type == instance_types::MODULE_CONTEXT_TYPE || instance_type == instance_types::SCRIPT_CONTEXT_TYPE
        {
            return optional::<pair<ContextRef, usize>, OptionalMoveBaseContextRef>::from_value(make_pair::<
                Ptr<ContextRef>,
                Ptr<usize>,
                _,
                _,
                ContextRef,
                usize,
            >(
                current, dist
            ));
        }
        let mut step: usize = 1;
        current = current.previous(broker, step.p());
        if step != 0 {
            return optional::from_nullopt_t(NULLOPT);
        }
        dist = dist.wrapping_add(1);
    }
}

impl MaglevCompilationUnit {
    pub unsafe fn initialize_specialization_context_from_known_context(
        &self,
        current: ContextRef,
        scope_info: ScopeInfoRef,
        has_incoming_context_scope: bool,
        specialize_to_function_context: bool,
    ) {
        let mut distance = optional_2::<usize>::new();
        if has_incoming_context_scope {
            if specialize_to_function_context {
                if current.map(self.broker()).instance_type() != instance_types::NATIVE_CONTEXT_TYPE {
                    self.m().specialization_context = OptionalContextRef::from_ref_context_ref(current);
                    distance.assign_value(0);
                }
            } else if V8_FLAGS.always_specialize_for_script_context.to_value() {
                let found = find_module_or_script_context(self.broker(), current);
                if found.to_bool() {
                    self.m().specialization_context = OptionalContextRef::from_ref_context_ref(found.arrow_mut().first);
                    distance = optional_2::from_value_2(found.arrow_mut().second);
                }
            }
        }
        self.m().incoming_context_scope_info =
            ContextScopeInfo::with_scope_info(OptionalScopeInfoRef::from_ref_scope_info_ref(scope_info), distance);
    }

    pub unsafe fn initialize_specialization_context_for_top_level(&self) {
        rt::dcheck!(!self.is_inline());
        // DCHECK(!specialization_context_initialized);
        let pair { first: scope_info, second: has_incoming_context_scope } =
            get_incoming_context_scope_info(self.broker(), self.shared_function_info.deref());
        if V8_FLAGS.always_specialize_for_script_context.to_value() {
            let func_ref = make_ref_assume_memory_fence_handle::<_, JSFunctionRef>(
                self.broker(),
                self.broker()
                    .canonical_persistent_handle_handle::<_, Tagged<JSFunction>>(self.info.toplevel_function()),
            );
            self.initialize_specialization_context_from_known_context(
                func_ref.context(self.broker()),
                scope_info,
                has_incoming_context_scope,
                self.info.specialize_to_function_context(),
            );
        } else {
            self.m().incoming_context_scope_info = ContextScopeInfo::with_scope_info(
                OptionalScopeInfoRef::from_ref_scope_info_ref(scope_info),
                optional_2::from_nullopt_t(NULLOPT),
            );
        }
    }

    pub unsafe fn initialize_specialization_context_for_inlined(
        &self,
        context: Ptr<ValueNode>,
        function: Ptr<ValueNode>,
    ) {
        rt::dcheck!(self.is_inline());
        rt::dcheck!(!context.is_null());
        rt::dcheck!(!function.is_null());
        // DCHECK(!specialization_context_initialized);
        let pair { first: scope_info, second: has_incoming_context_scope } =
            get_incoming_context_scope_info(self.broker(), self.shared_function_info.deref());
        if !V8_FLAGS.always_specialize_for_script_context.to_value() || !has_incoming_context_scope {
            self.m().incoming_context_scope_info = ContextScopeInfo::with_scope_info(
                OptionalScopeInfoRef::from_ref_scope_info_ref(scope_info),
                optional_2::from_nullopt_t(NULLOPT),
            );
            return;
        }
        // Case 1: Inlined unit with a known constant context (e.g. a known constant
        // JSFunctionRef, which could even be from another script).
        let constant_context = context.try_cast_mut::<HeapConstant, { NodeBase::OPCODE_OF_HEAP_CONSTANT as u16 }>();
        if !constant_context.is_null() {
            self.initialize_specialization_context_from_known_context(
                constant_context.ref_().as_context(),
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
        let fast_closure =
            function.try_cast_mut::<FastCreateClosure, { NodeBase::OPCODE_OF_FAST_CREATE_CLOSURE as u16 }>();
        if !fast_closure.is_null() {
            // DCHECK_EQ(fast_closure->shared_function_info(), *shared_function_info);
            rt::dcheck!(eq_object_ref(fast_closure.context_scope_info().value().base.base, scope_info.base.base));
            self.m().specialization_context = fast_closure.specialization_context();
            self.m().incoming_context_scope_info = fast_closure.context_scope_info();
            return;
        }
        let slow_closure = function.try_cast_mut::<CreateClosure, { NodeBase::OPCODE_OF_CREATE_CLOSURE as u16 }>();
        if !slow_closure.is_null() {
            // DCHECK_EQ(slow_closure->shared_function_info(), *shared_function_info);
            rt::dcheck!(eq_object_ref(slow_closure.context_scope_info().value().base.base, scope_info.base.base));
            self.m().specialization_context = slow_closure.specialization_context();
            self.m().incoming_context_scope_info = slow_closure.context_scope_info();
            return;
        }
        // Case 3: Dynamic closure via `FeedbackCell` cannot specialize to a
        // `FunctionContext`, so walk `caller->specialization_context()` outward to
        // find an enclosing `SCRIPT_CONTEXT_TYPE` or `MODULE_CONTEXT_TYPE`.
        let mut distance = optional_2::<usize>::new();
        if self.caller.specialization_context().has_value() {
            let found = find_module_or_script_context(self.broker(), self.caller.specialization_context().deref());
            if found.to_bool() {
                let outer_scope = found.arrow_mut().first.scope_info(self.broker());
                let mut curr = scope_info;
                let mut dist: usize = 0;
                loop {
                    if curr.equals(outer_scope.base.base) {
                        self.m().specialization_context =
                            OptionalContextRef::from_ref_context_ref(found.arrow_mut().first);
                        distance = optional_2::from_value_2(dist);
                        break;
                    }
                    if !curr.has_outer_scope_info() {
                        break;
                    }
                    curr = curr.outer_scope_info(self.broker());
                    dist = dist.wrapping_add(1);
                }
            }
        }
        self.m().incoming_context_scope_info =
            ContextScopeInfo::with_scope_info(OptionalScopeInfoRef::from_ref_scope_info_ref(scope_info), distance);
    }

    pub unsafe fn construct_with_caller(
        &self,
        info: Ptr<MaglevCompilationInfo>,
        caller: Ptr<Self>,
        register_count: i32,
        parameter_count: u16,
        max_arguments: u16,
    ) {
        self.m().info = info;
        self.m().caller = caller;
        self.m().shared_function_info = OptionalSharedFunctionInfoRef::new();
        self.m().bytecode = OptionalBytecodeArrayRef::new();
        self.m().feedback_cell = OptionalFeedbackCellRef::new();
        self.m().specialization_context = OptionalContextRef::new();
        self.m().incoming_context_scope_info = ContextScopeInfo::new();
        self.m().register_count = register_count;
        self.m().parameter_count = parameter_count;
        self.m().max_arguments = max_arguments;
        self.m().inlining_depth = if caller.is_null() { 0 } else { caller.inlining_depth.wrapping_add(1) };
    }

    pub unsafe fn broker(&self) -> Ptr<JSHeapBroker> { self.info.broker() }

    pub unsafe fn zone(&self) -> Ptr<Zone> { self.info.zone() }

    pub unsafe fn has_graph_labeller(&self) -> bool { self.info.has_graph_labeller() }

    // DCHECK(has_graph_labeller());
    pub unsafe fn graph_labeller(&self) -> Ptr<MaglevGraphLabeller> { self.info.graph_labeller() }

    pub unsafe fn is_tracing_enabled(&self) -> bool { self.info.is_tracing_enabled() }

    pub unsafe fn register_node_in_graph_labeller(&self, node: Ptr<Node>) {
        if self.has_graph_labeller() {
            self.graph_labeller().register_node(node.cast());
        }
    }

    pub unsafe fn get_top_level_compilation_unit(&self) -> Ptr<Self> {
        let mut unit = self.p();
        while unit.is_inline() {
            unit = unit.caller();
        }
        unit
    }

    pub unsafe fn is_osr(&self) -> bool { self.inlining_depth == 0 && self.info.toplevel_is_osr() }

    pub unsafe fn osr_offset(&self) -> BytecodeOffset {
        if self.is_osr() { self.info.toplevel_osr_offset() } else { BytecodeOffset::none() }
    }
}
